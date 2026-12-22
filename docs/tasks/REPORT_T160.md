Task T160

## Summary
Implemented the automatic bad-frame detector (`// PROBE-T160`) across `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`, and `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (no headers modified). Active only when `PS2X_RD_COMPARE=1` and `PS2X_CSLOG=1`, and gated on DoF frames via `g_ps2xOracleActive`.

## 1. Running `rd` with GS Raster Active (Takeover Switch)
- `ps2xRdTakeoverOn()` in `render/rd_view.cpp` is controlled by `PS2X_RD_VIEW=1` and `PS2X_RD_TAKEOVER=1` (with `PS2X_RD_TAKEOVER=0` or unset, `rd` runs while `GS::latchHostPresentationFrame()` still executes `m_backend->Flush()`, `m_backend->Sync()`, and `m_backend->Present(request)`).
- When `PS2X_RD_COMPARE=1` and `PS2X_CSLOG=1` are set, `ps2xRdTakeoverOn()` now returns `false` whenever the DoF gate (`g_ps2xOracleActive`) is active, forcing GS raster + `Present()` readback on DoF frames even if `PS2X_RD_TAKEOVER=1` is configured.
- `gs_frontend.cpp` enables `rdOracleNoteDofMatch()` and `rdOracleUpdateGate()` for `rdCompareEnabled()` as well as `rdOracleEnabled()`.

## 2. How the GS Image Is Read
- In `GS::latchHostPresentationFrame()` (`gs/gs_frontend.cpp`), when takeover is off and `m_backend->Present(request)` produces a `PresentationFrame` (`GSCpuBackend::PresentFromLocalMemory` reads the active display FBP in VRAM at PSMCT32/24/16/16S into `frame.pixels`, RGBA8, stride `640 * 4` bytes, `width x height`), a `std::shared_ptr<const std::vector<uint8_t>>` copy is stored in a 16-entry ring (`s_t160GsRing`) keyed by `hostSeq` (`g_hostPresentSeq`).
- `ps2xRdSetNext2dHostSeq(t160CurHostSeq)` tags the published `Rd2DFrame` (`Rd2DFrame::hostPresentSeq`) so `ps2xRdDraw()` in `render/rd_view.cpp` retrieves the exact GS `PresentationFrame` matching the 2D/3D composition being drawn via `ps2xGsGetCompareFrame()`.

## 3. How `rd` Is Read Back
- In `render/rd_view.cpp`, at the end of `ps2xRdDraw()` (after all 3D, enhancement, and 2D passes, before ImGui), `rdgfx_vk::scheduleCompareReadback()` queues a readback for the viewport `(vx, vy, vw, vh)` of the current frame.
- In `render/rd_gfx_vk.cpp::endFrame()`, right after `srcImage` (`s_vk.resolveImage` if MSAA, else `s_vk.colorImage`, format `VK_FORMAT_R8G8B8A8_UNORM`) is transitioned to `VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL` and before blitting to `swapImage`, `vkCmdCopyImageToBuffer` copies the clamped viewport region `(sx0, sy0, w, h)` into a per-frame-in-flight `HOST_VISIBLE | HOST_COHERENT` staging buffer (`s_vk.t160Slots[s_vk.curFrame]`).
- In `render/rd_gfx_vk.cpp::beginFrame()`, after `ps2xSdlVkBeginRdFrame()` has waited on that slot's fence, `ps2xRdOnCompareReadback()` runs on the completed buffer.

## 4. Scaling & Comparison
- `rd` is read back at its native render target viewport size `rdW x rdH`.
- The GS image (`gsW x gsH`, stride `640 * 4`) is nearest-neighbor sampled to `rdW x rdH` (`xMap[x] = x * gsW / rdW`, `yMap[y] = y * gsH / rdH`).
- RGB channels are compared (alpha ignored) with threshold `max(|dR|, |dG|, |dB|) > 24`:
  - Cheap pre-check samples 1/4 of pixels (`x += 2, y += 2`); only if differing pixels exceed `0.3%` does the full compare run.
  - Full compare counts `cmp_diff_px` and computes `cmp_bbox` (`x0-y0-x1-y1`).
  - `logs/cs_frames.csv` appends `cmp_diff_px,cmp_bbox` as the last two columns (empty when not compared).
  - When `cmp_diff_px` exceeds `0.5%` of `rdW * rdH`, `t160WritePng24()` writes `logs/cmp/f<csv_frame>_rd.png`, `logs/cmp/f<csv_frame>_gs.png`, and `logs/cmp/f<csv_frame>_diff.png` (24-bit RGB PNG, 3x amplified channel diff), capped at 30 frames per run.

## 5. Risks (Stall, Sync)
- **GPU/CPU stall**: Avoided for `rd` readback by using per-frame-in-flight staging buffers (`vkCmdCopyImageToBuffer` in `endFrame()`, read in `beginFrame()` after the frame fence completes) rather than `vkQueueWaitIdle`. However, forcing GS takeover off on DoF frames re-enables `GSCpuBackend::Present()` (VRAM snapshot + CPU de-swizzle) and CPU GS rasterization on those frames, which increases GS-thread CPU cost.
- **Sync / frame ordering**: Because `rd` readback completes `framesInFlight` frames later, `csLogFrame()` buffers `cs_frames.csv` rows in `s_csPendingCsvRows` when `PS2X_RD_COMPARE=1 && PS2X_CSLOG=1` and flushes them in exact `csv_frame` order once `ps2xRdOnCompareReadback()` completes (with a safety cap of 8 pending rows). The last 1-2 in-flight frames at process exit may not be flushed if the process terminates before their `beginFrame()` fence check.

STATUS: DONE
