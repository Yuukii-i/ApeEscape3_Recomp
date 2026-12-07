Task T89

Fixed the T88 compile error in `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`:
- Removed the duplicate `uint32_t csvPendingMark = 0;` member from `CadenceState` (kept the single `csvPendingMark` field under `// Mark & CSV`).
- Made all `s_cad.csvPendingMark` uses consistent: `cadOnPresent` (when flushing an uncompleted pending row), `cadShutdown`, and `ps2xCadenceRecordPic` all reset `s_cad.csvPendingMark = 0` when consuming the pending row, and `cadOnPresent` no longer copies and restores `csvPendingMark` across the new pending row setup.

Re-checked all T88 edits across the four files:
- `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`: verified `CadenceState` members, `cadEnsureCsvOpenLocked`, `cadAppendCsvRowLocked`, `cadOnPresent`, `cadTick1s`, `cadShutdown`, `ps2xCadenceMark`, `ps2xCadenceRecordPic`, and `ps2xCadencePicHudGet`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: verified `#include <deque>`, `extern void ps2xCadenceRecordPic(...)` signature match, `g_rdOrderQueue`/`g_rdOrderPending`/`g_rdOrderMode`/`g_rdOrderResetPending` declarations before use, `Rd2DFrame::seq`, `ps2xRdOrderGet`/`ps2xRdOrderToggle`, and `recordPicOrder` in `ps2xRdDraw`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: verified `extern` declarations and call sites for `ps2xCadencePicHudGet` and `ps2xRdOrderGet`.
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`: verified `extern void ps2xRdOrderToggle();` and its F6 key handler call site.

No other compile errors (duplicate members/locals, use before declaration, mismatched `extern` signatures, or missing includes) were found in the T88 edits.

STATUS: DONE
