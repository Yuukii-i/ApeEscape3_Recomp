Task T222

Not built, not run (per instructions). No .h touched.

## Touched (approximate line ranges, all marked FEAT-T222)
- shaders/cs_blur.frag: new (plain + ENH_MSAA variant, std140 UBO 176 bytes).
- CMakeLists.txt: SPIR-V rules for cs_blur / cs_blur_ms (~901-916, before the water.vert rule); both outputs added to
  `ps2x_rd_shaders` DEPENDS (~1053) and to the copy_if_different list (~1058). No flags/definitions touched.
- src/lib/render/rd_csblur_vk.inc: new (state s_csb, settings, resources, csBlurDraw, csBlurDestroy).
- src/lib/render/rd_gfx_vk.cpp: externs ps2xCsBlurWanted + ps2xLoadConfig (~60-61); csBlurDestroy fwd decl (~1267) and call in
  destroyTargets (~1722); enhTrack OR ps2xCsBlurWanted() (~3222); csBlurDraw fwd decl (~6265); include (~6273);
  rdgfx::drawCsBlur wrapper (~6577).
- src/lib/render/rd_view.cpp: drawCsBlur decl (~67) + no-op for non-SDL3 (~83); `bool ps2xCsBlurWanted()` (~86-111);
  `csBlurNow` + camera-vote condition (~12025-12033); f-block condition, ps2xScenerySetFlashInputs/ps2xEnhanceApply now
  gated by their old condition, `rdgfx::drawCsBlur(f)` before draw2dUntil (~12194-12225).

## Behaviour
- Settings: PS2X_CS_BLUR (0 = off), PS2X_CS_BLUR_FORCE=1, PS2X_CS_MBLUR (50), PS2X_CS_SMOOTH (20), PS2X_CS_BLUR_FILE
  ("<shutter%> <smooth%>", re-read every 0.5 s).
- Redraw (newComposition false, or same camera in the same host frame) reuses the stored UBO and the same history image.
  New composition: input hist[cur], result copied to hist[1-cur], then swap.
- Reset (no motion/history): first frame, >4 host frames gap, resize, enhBuildMotionPush failure, median > 12% of viewport
  width (3x3 grid at depth 0.99 and 0.999, needs >= 9 valid points). Invalid matrices: nothing recorded, state forgotten.
- All early returns happen before enhEndRendering, so nothing is recorded and no layout changes on them.
- Log: `[csblur] frames= newComp= reused= resets= cuts= medianPx= shutter= smooth=` once a second.

## Differences from the spec
- Each call in a host frame gets its own UBO + descriptor set (3 slots per frame in flight); a 4th call in one host frame
  returns false. Avoids rewriting a descriptor set already recorded this frame.
- Reuses dofCreatePipe and dofRenderQuad (helpers only; s_dof / s_motion untouched).
- `resets` counts every frame that dropped motion/history (cuts included); `cuts` counts the cut subset.
- Added a global `extern void ps2xLoadConfig();` in rd_gfx_vk.cpp (a block-scope extern inside the anonymous namespace
  would have bound to the wrong symbol).
- Viewport must be >= 1 px in both axes (the motion code only requires non-zero).

## Doubts
- Nothing compiled: check `-Werror` for unused `uSpare`/`slotHost`-like members and the CMake edits (spaces were verified).
- MSAA path (dofRenderQuad resolve + history copy from the resolve image) mirrors dofDrawHybrid but is untested.
- The blur alone now fills `f` and runs ps2xSceneryNoteCamFix bookkeeping when Enhanced is off; harmless but new.
- hasChosenCam depends on draw-batch camHash lookups (ps2xSceneryLookupLeanCamera); if it fails in a cutscene the raw
  g_rdGpu.camera is used, as before.

## T222b (FIX-T222b)
- src/lib/vu/vu1_func.inc: `extern bool ps2xCsBlurWanted();` (~85); beginLeanDraw evaluates it once into `csBlurCam`, ORed into
  `enhOrFg` (camera hash + RegisterLeanCamera) and into the f.camera/cameraValid gate (~3040, ~3081). Other gates
  (~2714 filter stats, ~4152 casters) do not feed the camera: left alone. PublishCamera is already unconditional.
- rd_csblur_vk.inc: csBlurSkipLog (1/s) for disabled|nocmd|matrices|resources|slots (slots covers both slot checks).
- rd_view.cpp: `[csblur] skip reason=nobatches` (1/s) when csBlurNow and drawBatches is empty.

STATUS: DONE
