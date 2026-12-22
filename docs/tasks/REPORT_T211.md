Task T211

Added `PROBE-T211` logging in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` around the `g_rdGpu.local2dBatches` UI layout loop (`L6770-L7043`):
- Reads `PS2X_LSEL_LOG` once into `s_t211Log` (enabled only when `PS2X_LSEL_LOG=1`).
- Tracks `s_t211Left`, `s_t211PrevHas17`, and `s_t211Lines` (capped at 4000 lines per run); sets `s_t211Left = 12u` on the frame where `uiTag == 17` first appears after a frame without it, and decrements `s_t211Left` once per frame after the loop.
- Logs `[t211] f=%u tag=%u tbp=%x tex=%d n=%u minX=%.0f maxX=%.0f minY=%.0f maxY=%.0f anchor=%d off=%.1f band=%d scale=%.3f fbW=%.0f` via `t211LogBatch` for batches reaching the `FIX-UI5` block (right after `anchor` and `lselOffset` are decided) and for textured `uiTag == 0` batches after skipping `FIX-UI5` (`anchor = -1` when stretched/skipped, `0`/`1`/`2` otherwise).
- No headers or CMake files touched; no build or run performed per task instructions.

STATUS: DONE
