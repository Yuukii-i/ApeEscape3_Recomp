Task T144

## Summary of Changes
- **Frontend (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`)**:
  - Added `PS2X_RD_DOFSKIP` (default on; `0` restores old behaviour) and `PS2X_RD_DOFLOG` (`1` enables once-per-second `[dofskip] dropped=%u` logging in `latchHostPresentationFrame()` via `rdDofLogTick()`).
  - Added `rdIsDofSkipBatch()` to match textured (`tme == 1`) batches with `psm == 0` where either:
    - `(a)` `tbp0 == 0x2A00` and `tw == 10` and `th == 10`, or
    - `(b)` `frame.fbp == 0x150` and `(tbp0 & 31) == 0` with `srcFbp = tbp0 >> 5` (`srcFbp != 0x150`) matching a display framebuffer page (`s_censusDisplayFbp`, active `dispfb1`/`dispfb2`, or `ps2xRdIsDisplayFbp(srcFbp)`).
  - Applied the skip in `GS::queueDraw()` before `ps2xRdNoteDraw()` and before appending to `s_rd2dVerts` / `s_rd2dBatches` / `s_rd2dFba` / `s_rdCutSeqRecs`, so dropped batches cost nothing downstream. Particle textures at `tbp0 == 0x2A00` (`psm == 0x13`) and FMV passes (`fbp == 0x150` with uploaded textures) do not match and are unaffected.
- **Renderer (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)**:
  - Added downstream `rdIsDofSkipBatch()` guards under `PS2X_RD_DOFSKIP` in `draw2dUntil()` (before `shouldDefer2d()`, preventing both immediate and deferred/late 2D drawing), in the `deferred2d` loop, in `isRd3dBatchDrawable()`, and in the main 3D draw loop (which also prevents `fg10RecCache` recording/replay).

## Composition Split & Boundary Analysis
- In `GS::queueDraw()`, the three DoF passes do **not** create extra flip/composition boundaries (`s_rdBoundaries`):
  - `wantClearCheck` requires `!prim.tme`, whereas all three DoF passes are textured (`tme == 1`).
  - `wantCopyCheck` requires `frame.fbp != 0` (excludes pass 3), `copySrcFbp != frame.fbp` (excludes pass 2 self-copy), and in default `s_rdPauseFixOn` mode requires `copyDstIsDisp` + full-screen bbox + `scW >= 480 && scH >= 400` (excludes pass 1's `fbp=0x150` and 128x112 tiles).
- Dropping these batches before `s_rd2dBatches.push_back()` leaves `s_rdBoundaries` batch indices consistent and avoids unnecessary vertex conversion, `ps2xRdNoteDraw()` texture hashing/decoding, and 2D buffer copies.

## Display Framebuffer Registration (`fbp 0x150`) & Screen-Draw Paths
- **`fbp 0x150` registration**: `rdNoteDispFbp()` in `gs_frontend.cpp` records every `DISPFB1` (`0x59`) and `DISPFB2` (`0x5b`) FBP into a 4-slot ring buffer (`s_rdDispFbps[0..3]`) that is **never cleared or reset** across FMV-to-gameplay transitions. Because gameplay typically only uses 2 display buffers (e.g. `0x0` and `0x70`), if an FMV or earlier display setup ever wrote `0x150` to `DISPFB1`/`DISPFB2`, `ps2xRdIsDisplayFbp(0x150)` remains `true` indefinitely.
- **Other paths that could draw from `fbp 0x150` passes into the screen**:
  1. **Pass (3) (`fbp=0`, `tbp0=0x2A00`)**: Targets the main display FBP (`filterFbp`), so `latchHostPresentationFrame()` always keeps it. When `0x150` is not in `s_rdDispFbps`, `ps2xRdIsFbFeedback()` returns `false` and `rd_view.cpp` draws the stale/unrendered `0x2A00` VRAM contents over the screen.
  2. **`PS2X_RD_2DFEEDBACK=1` (`s_rd2dFeedback`)**: If pass (3) covers `>= 0.9 * 512 * 448` into `filterFbp` from `tbp0=0x2A00`, `0x150` is added to `s_copySrcFbps`, causing `latchHostPresentationFrame()` to keep all `fbp=0x150` batches (passes 1 and 2) as `kept-feedback`.
  3. **`PS2X_RD_2DKEEPSMALL=1` / `PS2X_RD_2DKEEPALL=1`**: Keeps small 128x112 tiles (`14336 <= 0.25 * 512 * 448`) or all `fbp=0x150` batches in `latchHostPresentationFrame()`.
  4. **`isRdFbTexDisplayBatch()` / `findRdSnapTex()`**: In `rd_view.cpp`, if `0x150` is in `s_rdDispFbps` (with `PS2X_RD_FBTEX=1` and `PS2X_RD_FBTEX_CT=1`) or `s_snapSlots` (via `ps2xRdNoteSnapshot(0x150, ...)`), pass (3) bypasses `ps2xRdIsFbFeedback()` and substitutes `s_prevTexId` or a snapshot texture.
  5. **3D path (`isRd3dBatchDrawable` / main 3D loop)**: If `0x150` is in `s_rdDispFbps`, `ps2xRdIsDisplayFbp(0x150)` would not filter out `fbp=0x150` batches as off-screen RTs (guarded now by `rdIsDofSkipBatch()` as well).

## Verification
- Not built or run per task instructions (`DO NOT run the game. Do not build. Do not commit.`).

STATUS: DONE
