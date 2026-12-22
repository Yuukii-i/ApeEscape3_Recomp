Task LEAN1

## Deliverables
- [lean_regs.py](file:///C:/ApeEscape3_Recomp/tools/lean_regs.py): Python 3 (standard library only) translator that reads a PC list and emits a `.inc` file with `LEAN_` helpers, `copy_<pc>`, `lean_<pc>`, and `kLeanAb[]`.
- [lean1_list.txt](file:///C:/ApeEscape3_Recomp/docs/tasks/lean1_list.txt): Contains `102018`, `51f6bc`, `26831c`, `441f70`, `3bf9a0`.
- No files in `recomp_source/` or elsewhere were modified. Per instructions, no terminal commands were run (`lean_regs.py` was not executed).

## Transformation Design
- **GPRs (`r1`..`r31`)**: `uint64_t r<n>` declared without initializers at the top of `lean_<pc>` and loaded via `Ps2GprLo64(ctx, n)` before `switch (ctx->pc)`. `SET_GPR_U32`/`S32` sign-extend 32-bit values to `uint64_t`; `SET_GPR_ZE32` zero-extends; `SET_GPR_U64`/`S64` assign directly. Register `0` reads as `0U`/`0`/`0ULL`/`0LL` and is never written.
- **128-bit GPR / MMI (`GPR_VEC`, `SET_GPR_VEC`, `lq`/`sq`, `PS2_P*`)**: Dirty source locals (`r<n>`, `vf<n>`, `f<n>`) are flushed to `ctx` before the statement, `READnn`/`WRITEnn` inside it are converted to `LEAN_READnn`/`LEAN_WRITEnn`, and destination locals are reloaded from `ctx` afterward.
- **FPU / VU0 / HI-LO**: `ctx->f[n]` -> `float f<n>`, `ctx->vu0_vf[n]` -> `__m128 vf<n>`, `ctx->vu0_acc` -> `__m128 vu0_acc`, `ctx->f_acc` -> `float f_acc`, `ctx->hi`/`lo`/`hi1`/`lo1` -> `uint64_t`. `ctx->fcr31`, `ctx->sa`, and other `ctx` fields remain in `ctx`.
- **Static dirty tracking, FLUSH & RELOAD**: `lean_flush` writes back only registers/fields statically written by the function; `lean_reload` reloads all registers/fields statically used. Both are defined as `[&]` lambdas before `switch (ctx->pc)` so no `goto` jumps over them and `ctx` is captured by reference.
- **`eeCheckpointDue`**: `PS2Runtime::eeCheckpointDue(uint32_t cycles = 32u)` takes no `ctx` parameter and cannot modify `ctx` when returning `false`. Therefore `ctx->pc` and `lean_flush()` are emitted only inside the `if (runtime->eeCheckpointDue())` true-branch before `return;`.
- **Memory helpers (`LEAN_READ8..128`, `LEAN_WRITE8..128`)**: Inline fast path via `Ps2FastRead8` / `Ps2FastReadT<T>` and `Ps2FastWrite8` / `Ps2FastWriteT<T>` (retaining `PS2_RAM_MASK` and wrapped-read/write handling while dropping `ps2TraceGuestWrite` / `g_ps2wwLen` and `g_an1`), with `if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]` setting `ctx->pc = pcv`, calling `lean_flush()`, invoking `runtime->LoadNN`/`StoreNN`, and calling `lean_reload()`.
- **PC / delay-slot metadata**: Drops `ctx->in_delay_slot`, `ctx->branch_pc`, and per-instruction `ctx->pc` stores except before `PS2_DCALL`, `dispatchGuestBranch`, `eeCheckpointDue` true-branches, `JR $ra` returns, and function end.

## Hand-Checked Verification (`sub_00441F70` and first 100 lines of `sub_00102018`)
- **No `goto` over initialized declarations**: All `r<n>`, `f<n>`, `vf<n>`, `vu0_acc`, and `lean_flush`/`lean_reload` are declared/assigned before `switch (ctx->pc)`.
- **No missing macro names**: All `GPR_*`, `SET_GPR_*`, `READ*`, `WRITE*` are lowered to `r<n>` expressions or `LEAN_READ*`/`LEAN_WRITE*` defined in `LEAN_HELPERS`.
- **Lambda `ctx` capture**: `lean_flush` and `lean_reload` use `[&]` inside `lean_<pc>`, capturing `ctx` (`R5900Context* __restrict ctx = ctx_in`) and all register locals by reference.

## Expected Output for 8 Instructions

From `sub_00441F70`:
```cpp
    // 0x441f70: <word>  lqc2        $vf2, 0x0($a2)
    vf2 = _mm_castsi128_ps(LEAN_READ128(0x441f70u, ADD32(static_cast<uint32_t>(r6), 0)));
    // 0x441f74: <word>  daddu       $v0, $a0, $zero
    r2 = (uint64_t)((uint64_t)r4 + (uint64_t)0ULL);
    // 0x441f84: <word>  vmulax.xyzw $ACC, $vf8, $vf2x
    { __m128 res = PS2_VMUL(vf8, _mm_shuffle_ps(vf2, vf2, _MM_SHUFFLE(0,0,0,0))); vu0_acc = _mm_blendv_ps(vu0_acc, res, _mm_castsi128_ps(_mm_set_epi32(-1, -1, -1, -1))); }
    // 0x441fb4: <word>  sqc2        $vf4, 0x0($a0)
    LEAN_WRITE128(0x441fb4u, ADD32(static_cast<uint32_t>(r4), 0), _mm_castps_si128(vf4));
```

From `sub_00102018`:
```cpp
    // 0x102018: <word>  addiu       $sp, $sp, -0x50
    r29 = (uint64_t)(int64_t)(int32_t)((int32_t)ADD32(static_cast<uint32_t>(r29), 4294967216));
    // 0x102020: <word>  sd          $s3, 0x18($sp)
    LEAN_WRITE64(0x102020u, ADD32(static_cast<uint32_t>(r29), 24), r19);
    // 0x10204c: <word>  bnez        $t7, . + 4 + (0xF << 2)
    {
        const bool branch_taken_0x10204c = (r15 != 0ULL);
        // 0x102050: <word>  addiu       $a0, $a0, 0x13 (Delay Slot)
        r4 = (uint64_t)(int64_t)(int32_t)((int32_t)ADD32(static_cast<uint32_t>(r4), 19));
        if (branch_taken_0x10204c) {
            goto lean_label_10208c;
        }
    }
    // 0x102054: <word>  jal         func_101574
    r31 = (uint64_t)(int64_t)(int32_t)(0x10205Cu);
    ctx->pc = 0x101574u;
    lean_flush();
    if (!PS2_DCALL(0x101574u, 0x10205Cu)) {
        return;
    }
    lean_reload();
```

STATUS: DONE
