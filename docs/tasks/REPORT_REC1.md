Task REC1

Implemented the PS2X_CALLREC=1 call and jump recorder across the three requested `.cpp` files without modifying any headers:

1. `PS2Recomp/ps2xRuntime/src/lib/ps2_dcall.cpp` (`// DEV-REC1`):
   - Defined `extern const bool g_callRecEnabled` from `PS2X_CALLREC=1` above `g_ps2DcallSlowMode`.
   - Updated `g_ps2DcallSlowMode` to return `true` when `g_callRecEnabled` is set.

2. `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp` (`// DEV-REC1`):
   - Added `g_callRecEnabled` to `anyRare` in `PS2Runtime::dispatchGuestBranch`.
   - Added `ps2xCallRecProcessPending()` and `ps2xCallRecNote(...)` at the start of `dispatchGuestBranchRare`, recording calls and jumps without altering `ctx`, guest memory, timing accounting, or the return value.
   - Recorded per-target-PC counts, `first_order`, `kind`, and up to 6 samples (`src`, `ra`, `a0`, `a1`, `a2`, `a3`, and `vt` when `a0` is a non-zero 4-aligned main-RAM address with `(a0 & 0x1FFFFFFF) < 0x02000000`), plus per-`(sourcePc, targetPc)` edge counts and `first_order`.
   - Reserved `65536` entries in both `std::unordered_map`s, capped each at `400,000` entries with a one-time log if hit.
   - On stop, moved the maps out and wrote `logs/callrec/<name>_fn.csv` and `logs/callrec/<name>_edge.csv` sorted by `first_order` on a dedicated `std::thread`, joined on subsequent stops and via a static exit guard (`CallRecWriterGuard`).
   - Added `[rec] started`, `[rec] stopped name=<name> calls=<n> functions=<n> edges=<n>`, and `[rec] written <path>` logs.

3. `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (`// DEV-REC1`):
   - Added `rec start` and `rec stop <name>` commands using `ps2xCallRecRequestStart()` / `ps2xCallRecRequestStop(...)` (atomics + mutex for name).
   - Sanitized `<name>` to `[A-Za-z0-9_-]`, max 40 characters, defaulting to `"rec"` if empty.
   - Logged `[rec] needs PS2X_CALLREC=1` when `g_callRecEnabled` is false.

Verification: Not compiled or run (terminal commands and builds were disabled per task instructions).

STATUS: DONE
