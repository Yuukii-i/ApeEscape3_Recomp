Task T124

## Changes Made
- Modified `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (marked `// FIX-T124`):
  - Line 4473: Added cached `s_uiWide` (`PS2X_UI_WIDE`, default on; `PS2X_UI_WIDE=0` disables) alongside `s_shopWide` (`PS2X_SHOP_WIDE`).
  - Line 4553: Generalized the `anchor == 0 && b.scissor != 0ull` wide-scissor case so it applies to every `uiTag` instead of only `uiTag == 26u`, using `((uiTag == 26u) ? s_shopWide : s_uiWide)` while keeping `scaleToShader < 0.999f` and `(sx1 - sx0) >= 0.85f * fbW`.
  - Preserved case ordering so the `uiTag == 17u` level-select cases (lines 4541-4552) still take precedence, and left `anchor != 0` (FIX-UI6), vertex positions, the `uiTag == 26u` backdrop strip rule (lines 4474-4483), and 4:3 output unchanged.

## Other Places in `rd_view.cpp` Where 2D Batches Are Scissored or Clipped in Widescreen
1. **HUD safe-area margin scissor (`FIX-UI6`, lines 4568-4574)**: For `s_uiLayout && uiTag != 0u` with `anchor != 0` and `m > 0.0f` and `b.scissor != 0ull`, `b.scissor` X bounds are clamped to `[floor(m), ceil(fbW - m) - 1]`.
2. **Snowflake batch scissor (`FIX-SNOW1`, lines 4458-4462)**: For `snowFrame` flake batches with `b.scissor != 0ull`, only `x1` is widened to `fbW - 1.0f` (`x0` is left unchanged).
3. **Fallback / `uiTag == 0u` / `menuFrame` path (lines 4577-4611)**: Batches that do not enter `if (s_uiLayout && uiTag != 0u)` (including `uiTag == 0u` and `menuFrame` batches) only widen `b.scissor` when `isSunItem` is true (lines 4589-4593). Non-sun batches keep their original `b.scissor`.
4. **Draw-time GS scissor mapping (`applyScissor`, lines 5265-5331; called for 2D batches at lines 5948, 7798, and 7928)**:
   - Lines 5277-5285: If a batch's GS scissor is not full-width (`!(x0 <= 0.0f && xe >= fbSize[0])`), its horizontal bounds `x0` and `xe` are mapped through `k = (g_ps2xWsMode != 1 && g_rdAspectK > 1.0f) ? g_rdAspectK : 1.0f`, clipping it to the game's 4:3 screen area in widescreen (this affects any `uiTag == 0u` or `menuFrame` batch with a non-full-width GS scissor, as well as `uiTag != 0u` batches whose scissor was not widened).
   - Lines 5292-5304 and 5319-5323 (`boxClipped`): Intersects/sets the GL/VK scissor to `(vx, vy, vw, vh)` when `vw < rw || vh < rh`.
5. **Scissor visibility cull (`isRdScissorVisible`, lines 2826-2838; called by `applyScissor` at line 5266)**: Skips batches whose GS scissor lies outside `0..fbW` / `0..fbH` or is inverted.

STATUS: DONE
