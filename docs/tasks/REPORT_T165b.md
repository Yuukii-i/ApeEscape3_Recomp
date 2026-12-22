Task T165b

## Changes
1. `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
   - Removed the stray `EXPERIMENT-T165` `g_t165SkipDofBuf` block (7 lines, formerly lines 3080-3086) from the end of `ps2xGsGetCompareFrame`.
   - Kept the intended `g_t165SkipDofBuf` definition (line 501), the `rdIsDofSkipBatch` check (lines 539-545, marked `// PROBE-T165`), and the `gs_2d` logging use (line 7286, now line 7279 after the 7-line removal).
2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - Verified `<atomic>` is included (line 15).
   - Moved `extern std::atomic<bool> g_t165SkipDofBuf; // PROBE-T165` from line 1676 (before `rdIsDofSkipBatch`) up to line 584 (immediately after the T164 extern at line 583), before its first use at line 1481 (formerly 1480).
   - Verified `rdIsDofSkipBatch` in `rd_view.cpp` retains its single `EXPERIMENT-T165` check at lines 1701-1707 (now 1700-1706).

Note: Shell/terminal commands were not run per instructions, and no full-file grep tool was available; targeted line ranges in both files were inspected directly, and no build was run.

STATUS: DONE