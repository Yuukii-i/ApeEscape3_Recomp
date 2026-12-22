Task T176

## Summary of Changes
Reverted the T175 VIF1 pipe suppression stopgap in `.cpp` files only:
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - Removed `g_fixT175PipeOffUntilMs` and `ps2xVifPipeSuppressed()` (20 lines marked `// FIX-T175`).
  - Removed the `nowMs` computation and `g_fixT175PipeOffUntilMs.store(...)` call inside `if (isDofBatch)` in `GS::queueDraw` (3 lines marked `// FIX-T175`).
- `PS2Recomp/ps2xRuntime/src/lib/ps2_vif1_interpreter.cpp`:
  - Removed `extern bool ps2xVifPipeSuppressed(); // FIX-T175`.
  - Removed `&& !ps2xVifPipeSuppressed(); // FIX-T175` from `vpOn` in `PS2Memory::processVIF1Data`, restoring `!verifyActive;` at the end of the `&&` chain.

All `PROBE-T1xx` code and all headers were left untouched.

## Verification
- Re-read the edited sections in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (lines 75-95 and 7610-7640) and `PS2Recomp/ps2xRuntime/src/lib/ps2_vif1_interpreter.cpp` (lines 30-45 and 2780-2800) to confirm the `FIX-T175` code is removed and the `vpOn` expression ends with `!verifyActive;`.
- Directory-wide search across `PS2Recomp/ps2xRuntime/src` for `FIX-T175`, `ps2xVifPipeSuppressed`, and `g_fixT175PipeOffUntilMs` was not executed because no file-search/grep tool is available and shell/terminal commands were disallowed.
- Did not build, run the game, or commit.

STATUS: DONE
