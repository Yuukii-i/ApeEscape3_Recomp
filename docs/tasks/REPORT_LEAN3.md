Task LEAN3

## Changes Made
- `PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`: Added `void ps2xLeanInstall(PS2Runtime &rt)` (`// DEV-LEAN3`).
  - Returns immediately with no side effects or logs if `PS2X_LEAN` is unset, empty, or `"0"`.
  - When `PS2X_LEAN=1`, iterates every non-zero entry in `kLeanAb[]`. When `PS2X_LEAN=<hex,hex,...>`, parses comma-separated hex PCs (with or without `0x` prefix) and looks up each in `kLeanAb[]` (logging skipped entries if not found).
  - Checks `rt.hasFunction(pc)` before calling `rt.lookupFunction(pc)` (since `lookupFunction` returns a non-null `missingFunction` lambda and logs an error when a slot is null), skipping and logging if null or already equal to `entry.lean`.
  - Scans slots from `pc` up to `min(pc + 0x8000, g_ps2RecompiledFunctionTableEnd)` (bounded by `g_ps2RecompiledFunctionTableSlotCount`) and calls `rt.replaceFunction(addr, entry.lean)` for every slot whose pointer equals `orig`, stopping after `0x2000` bytes without a matching slot.
  - Logs `[lean] pc=0x... skipped (<reason>)` for each skipped entry and `[lean] installed N functions, M slots` at completion.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`: Added one call line `extern void ps2xLeanInstall(PS2Runtime &); ps2xLeanInstall(*this); // DEV-LEAN3` in `PS2Runtime::run()` right after the `PS2X_FNREPLAY` and `PS2X_LEANAB` early-exit blocks and before `gameThread` starts.

## How Hand-Rewritten Functions and Thunks Are Detected
- The original generated function pointer (`sub_...` in `recomp_source/ps2_recompiled_functions.h`) is not available in `lean_ab.cpp`: `kLeanAb` only stores `{pc, copy, lean}`, `ps2_runtime` does not include `recomp_source/` headers, and `g_ps2RecompiledFunctionTable` is overwritten in-place without a backup table.
- Generated functions populate both their entry slot `pc` and interior/resume slots (`pc + 4`, ...) with the same function pointer, whereas hand-rewritten functions (`ee_gfx_decomp.cpp`) and dev hooks/thunks (`ps2_runtime.cpp`, `free_cam.cpp`, `dev_console.cpp`, `registerConfigStubs`) call `replaceFunction(pc, fn)`, which overwrites only the single entry slot at `pc`.
- Since every MIPS function is at least 8 bytes (instruction + delay slot), `pc + 4` cannot belong to a different function. Therefore, if the slot at `pc + 4` is within the table, non-null, and differs from `orig`, `pc` was overwritten by `replaceFunction` and is skipped as a hand-rewritten function or thunk.

## Verification
- Not built or run (per task constraints: file tools only, no terminal commands).

STATUS: DONE
