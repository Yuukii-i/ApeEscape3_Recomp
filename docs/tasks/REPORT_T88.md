Task T88

Summary of changes (`.cpp` only, marked `// FIX-T88`, no headers or `recomp_source` modified):

1. **Picture-order probe** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`, `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`):
   - Added `Rd2DFrame::seq` assigned monotonically from `++g_rd2dSeq` at publish time in `ps2xRdPublish2D`.
   - In `ps2xRdDraw`, each present records the drawn 3D and 2D sequence numbers (`pic3dSeq`, `pic2dSeq`), the step since the previous present (`b` = negative/back, `0` = repeat, `1` = +1, `2+` = skip), and the reason (`new`, `prev`, `partial`, `keep`, `empty`) via `ps2xCadenceRecordPic`.
   - Added `| pic step b/0/1/2+=%u/%u/%u/%u why new/prev/partial/keep/empty=%u/%u/%u/%u/%u` to the 1 s `[cad]` log line.
   - Added `| pic rep %u skip %u  ORDER %s` to the cadence HUD line in `ps2_debug_panel.cpp` via `ps2xCadencePicHudGet` and `ps2xRdOrderGet`.
   - Added `pic_seq,pic_step` columns to `PS2X_CADENCE_CSV` (completed when `ps2xCadenceRecordPic` runs, or flushed as `0,0` if a present bypasses `ps2xRdDraw` such as a classic frame).

2. **Strict in-order mode** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`):
   - Default ON (`PS2X_RD_ORDER=0` restores the old `g_rd2dFrames[0]/[1]` chooser).
   - Producer side (`ps2xRdPublish2D` and `ps2xRdPublishLean`) checks completeness against `g_rd3dRing` (`rdRingCoversRanges`) and enqueues complete publishes into `g_rdOrderQueue` (bounded to 3 entries).
   - Consumer side (`ps2xRdDraw`) drops any entry with `seq <= s_drawn2dSeq`, drops the oldest once if `g_rdOrderQueue.size() > 2`, and consumes one entry per present; if empty, it repeats the last composition.
   - **Sequence-to-composition mapping & protections**:
     - Each `Rd2DFrame::seq` identifies one game-frame 2D publish and its `mainRanges` 3D kick-serial ranges. Both `g_rdGpu.local2dBatches` (2D) and `g_rdGpu.drawBatches` (3D filtered by `mainRanges`) come from that same `chosen2d` publish.
     - Cases where 3D and 2D cannot come from the same game frame in today's code: (a) 2D-only frames with empty `mainRanges` (menus/loading/movies/noMainFrames), (b) evicted 3D ring slots where `candBatches` is empty, (c) classic-fallback frames (`g_rdFrameIsClassic`) that bypass `ps2xRdDraw`, and (d) `PS2X_RD_FBTEX` framebuffer-feedback draws that intentionally sample an earlier frame's backbuffer texture.
     - Existing protections (`candDrawable3d == 0 && prevDrawn3dCount > 0`, `FIX-E8g` `stale` check and 3-frame hold cap, `g_rdFrameIsClassic`, and `ps2xRdTakeoverOn`) are preserved and hold the last drawn picture (`s_drawn2dSeq` / `s_drawn3dSeq`), never an older sequence number. `FEAT-RD37` partial rejection is bypassed in strict mode so boundary-complete frames are not rejected when the camera sees less geometry.

3. **Live toggle** (`PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`, `rd_view.cpp`, `ps2_debug_panel.cpp`):
   - `F11` is already bound to `checkF11FullscreenToggle()` in `ps2_sdl_platform.cpp` (and `s_rdShow` in the raylib loop), so `F6` (`SDL_SCANCODE_F6`) was bound to `ps2xRdOrderToggle()`.
   - Toggling logs `[rdorder] on` / `[rdorder] off`, resets the strict queue cleanly, and updates `ORDER ON` / `ORDER OFF` on the cadence HUD line.

4. **`PS2X_SYNC_DISPLAY` default** (`PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`):
   - Changed `getSyncEnvMode()` to return `kSyncEnvOff` (0) when `PS2X_SYNC_DISPLAY` is unset or empty, while keeping all T86/T87 sync code intact.

Note: Build and runtime execution were not run in this headless session (shell commands forbidden by task instructions).

STATUS: DONE
