Task TP1

Implemented TP1 (dev console commands `where`/`tp`/`cap` and the `PS2X_LEANAB` A/B replay harness) under `PS2Recomp/ps2xRuntime/`:

- `src/lib/dev/dev_console.cpp`:
  - Extended `where` (dispatched onto the GameThread via `devConsoleAreaUpdateWrapper`) to preserve the existing scene/vtable/stage/spawn line and log `pos=x y z` (`%.4f`) from `0x647B00` plus the first 12 4-byte-aligned RAM addresses matching those 12 bytes.
  - Added `tp <x> <y> <z>` to collect up to 32 4-byte-aligned RAM addresses matching `0x647B00` (including `0x647B00` and `0x785BC0`), log the count and addresses, write the new position for 6 frames (`[dev] tp done`), and log `[dev] tp check pos=x y z` 60 frames later.
  - Added `cap <hexpc> [skip] [count]` (defaults `200`, `4`) with 8 static thunks (`kCapThunks`), GameThread call counting when `ctx->pc == hexpc`, writing `logs/cap/<hexpc>_<k>.bin` (`AE3CAP1\0`, `pc`, `sizeof(R5900Context)`, raw `R5900Context`, 16 KB scratchpad, 32 MB RAM) every 37th call after `skip`, always calling the original function, and restoring the table slot after the last capture (`[dev] cap 0x... done`).
- `src/lib/dev/lean_ab.cpp`:
  - Added `ps2xLeanAbRun(PS2Runtime &rt)` active when `PS2X_LEANAB=<dir>` is set.
  - Included `ps2_runtime.h`, `ps2_runtime_macros.h`, `ps2_dcall.h`, `ps2_syscalls.h`, and `ps2_stubs.h` before `#if __has_include("../../../../../logs/lean/lean_ab_funcs.inc")`, falling back to an empty registry with a log message when the `.inc` is absent.
  - Runs `table`, `copy`, and `lean` with `g_ps2xSuppressCheckpoint = true` (without setting `g_fnReplayActive`), checks correctness across `pc`, 128-bit GPRs, `hi`/`lo`/`hi1`/`lo1`, `sa`, FPRs, `fcr31`, `f_acc`, VU0 `vf`/`vi`/`acc`/flags/`Q`, RAM, and scratchpad (ignoring `in_delay_slot` and `branch_pc`, reporting up to 8 diffs).
  - Builds a 64-byte block undo list from the `table` run, skips timing with a log if `ret_pc != $ra`, and otherwise runs 9 alternating rounds (>= 20 ms each) subtracting median restore time and logging `[leanab] pc=0x.. cap=k table=..ns copy=..ns lean=..ns lean/copy=0.xx diff=0|N` and `[leanab] done`.
- `src/lib/ps2_runtime.cpp`:
  - Added `PS2X_LEANAB` check in `PS2Runtime::run()` calling `ps2xLeanAbRun(*this)` and exiting via `std::quick_exit(0)`.
- `CMakeLists.txt`:
  - Added `src/lib/dev/lean_ab.cpp` next to `src/lib/dev/dev_console.cpp`.

Not built or executed (file tools only, as instructed).

STATUS: DONE
