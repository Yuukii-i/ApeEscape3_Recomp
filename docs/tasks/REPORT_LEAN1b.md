Task LEAN1b

## Summary of Changes in [lean_regs.py](file:///C:/ApeEscape3_Recomp/tools/lean_regs.py)

1. **No lambdas, no flush/reload around memory accesses (`LEAN_HELPERS` & macros)**:
   - Removed `FlushFn`/`ReloadFn` template parameters and `flush()`/`reload()` calls from `LEAN_Read8/16/32/64/128` and `LEAN_Write8/16/32/64/128`. The special-address path now only sets `ctx->pc = pcv;` and calls `runtime->LoadNN`/`StoreNN`.
   - Removed `lean_flush, lean_reload` arguments from `LEAN_READ*` and `LEAN_WRITE*` macros.
   - Replaced `build_flush_reload_lambdas` with `build_flush_reload_macros(pc_hex, usage)`, emitting `#define LEAN_FLUSH_<pc>() do { ... } while (0)` and `#define LEAN_RELOAD_<pc>() do { ... } while (0)` before each `lean_<pc>` function and `#undef LEAN_FLUSH_<pc>` / `#undef LEAN_RELOAD_<pc>` after it.
   - Replaced all `lean_flush();` / `lean_reload();` call sites with `LEAN_FLUSH_<pc>();` / `LEAN_RELOAD_<pc>();`.
   - Added `RE_LAMBDA` detection on the original function body and `[LAMBDA]` printing in `main()`.
   - Added an address-taken guard in `is_recognized_stmt` so any statement taking `&ctx->f[...]`, `&ctx->vu0_vf[...]`, `&ctx->vu0_acc`, `&ctx->f_acc`, or `&ctx->hi/lo/hi1/lo1` falls back to `LEAN_FLUSH_<pc>()` + original statement + `LEAN_RELOAD_<pc>()` rather than taking the address of a local.
   - `transform_128bit_stmt` continues to flush only the source registers of the 128-bit/MMI statement and reload only its destination register(s) (extended destination reload to cover `SET_GPR_U32/S32/ZE32/U64/S64` in addition to `SET_GPR_VEC`).

2. **`if (ctx->pc == 0x...u)` tests inside the body**:
   - `transform_function` now counts `if (ctx->pc == ...)` tests in `stats.pc_tests` and `main()` prints `pc_tests=<N>` per function.
   - When `has_pc_tests` is true, `transform_lines` preserves `ctx->pc = ...;` stores that directly precede a label (`label_...:`), a `goto label_...;`, or `if (ctx->pc ==`, ensuring fallthrough paths and delay-slot resume paths leave `ctx->pc` with the exact value expected by any subsequent `ctx->pc ==` test.

3. **Multi-line fallbacks (`dispatchGuestBranch` / `PS2_DCALL`)**:
   - Fixed the `JR $ra` return-block check in `transform_lines` to match `"PS2Runtime::GuestBranchKind::Return" in block_text` instead of `"jumpTarget" in block_text and "return;" in block_text`, which previously misclassified `IndirectCall` (`JALR`) blocks as return blocks and caused flush/reload statements to be emitted around `return;`.
   - Added `const uint32_t jumpTarget` recognition to `is_recognized_stmt`.
   - Handled both single-line and multi-line `if (!PS2_DCALL(...)) { return; }` and `if (!runtime->dispatchGuestBranch(...)) { return; }` with `LEAN_FLUSH_<pc>();` before, plain `return;` inside, and `LEAN_RELOAD_<pc>();` after.

## Expected Generated Snippets (traced from [sub_003BF9A0_0x3bf9a0.cpp](file:///C:/ApeEscape3_Recomp/recomp_source/sub_003BF9A0_0x3bf9a0.cpp), not executed due to no-terminal-command constraint)

### `0x3bfac0`-`0x3bfac8` in `0x3bf9a0`
```cpp
lean_label_3bfac0:
    // 0x3bfac0: <word>  jalr        $v0
lean_label_3bfac4:
    if (ctx->pc == 0x3BFAC4u) {
        // 0x3bfac4: <word>  addiu       $a1, $a1, 0x10 (Delay Slot)
        r5 = (uint64_t)(int64_t)(int32_t)(ADD32(static_cast<uint32_t>(r5), 16));
        ctx->pc = 0x3BFAC8u;
        goto lean_label_3bfac8;
    }
    {
        const uint32_t jumpTarget = static_cast<uint32_t>(r2);
        r31 = (uint64_t)(int64_t)(int32_t)(0x3BFAC8u);
        // 0x3bfac4: <word>  addiu       $a1, $a1, 0x10 (Delay Slot)
        r5 = (uint64_t)(int64_t)(int32_t)(ADD32(static_cast<uint32_t>(r5), 16));
        ctx->pc = jumpTarget;
        LEAN_FLUSH_3bf9a0();
        if (!runtime->dispatchGuestBranch(rdram, ctx, jumpTarget, 0x3BFAC0u, 0x3BFAC8u, PS2Runtime::GuestBranchKind::IndirectCall, "JALR")) {
            return;
        }
        LEAN_RELOAD_3bf9a0();
    }
    ctx->pc = 0x3BFAC8u;
lean_label_3bfac8:
```

### One `READ32` statement (`0x3bfad4` in `0x3bf9a0`)
```cpp
    r21 = (uint64_t)(int64_t)(int32_t)((int32_t)LEAN_READ32(0x3bfad4u, ADD32(static_cast<uint32_t>(r19), 4)));
```

### One `GPR_VEC` statement (`transform_128bit_stmt`)
For a statement such as `SET_GPR_VEC(ctx, 4, PS2_PADDW(GPR_VEC(ctx, 5), GPR_VEC(ctx, 6)));` (where `r5` and `r6` are in `usage.dirty_gprs` and `r4` is in `usage.used_gprs`), `transform_128bit_stmt` emits:
```cpp
    Ps2SetGprLo64(ctx, 5, r5);
    Ps2SetGprLo64(ctx, 6, r6);
    SET_GPR_VEC(ctx, 4, PS2_PADDW(GPR_VEC(ctx, 5), GPR_VEC(ctx, 6)));
    r4 = Ps2GprLo64(ctx, 4);
```

STATUS: DONE
