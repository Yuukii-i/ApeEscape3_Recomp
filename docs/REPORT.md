Task BM1

## Changes (`// FEAT-BEAMDRAFT`)
1. **Draft State & API (`src/lib/render/rd_lamps.h`, `src/lib/render/rd_lamps.cpp`)**:
   - Added `RdBeamDraft`, `rdBeamFromDraft()`, and `RdLampSnapshot::beamDraft` (no `rd_enhance.h` edit needed).
   - Added `ps2xBeamDraftActive`, `ps2xBeamDraftStartFromCamera`, `ps2xBeamDraftStartEdit`, `ps2xBeamDraftSet`, `ps2xBeamDraftAdjustHeight`, `ps2xBeamDraftAdjustWidth`, `ps2xBeamDraftAdjustSpread`, `ps2xBeamDraftConfirm`, and `ps2xBeamDraftCancel`.
   - Starting a draft switches mist brush, grass brush, and area mode off; confirming adds or replaces the beam as a single undo step; cancelling or reloading stage clears it.
2. **Input & Camera Controls (`src/lib/platform/ps2_sdl_platform.cpp`)**:
   - `B` in free camera starts a draft from camera position/forward.
   - `Enter` confirms and `Escape` cancels an active draft; toggling free camera off (`F2`) cancels it.
   - `Alt+wheel` (height Y), `Ctrl+wheel` (width), and `Shift+wheel` (spread) adjust the active draft and are consumed without affecting camera speed or brushes.
3. **Raycast, Handle Dragging & Real Beam Preview (`src/lib/render/rd_enhance_vk.inc`)**:
   - Extracted `raycastScenery` helper; resolves `pendingInitHit` for both `B` (surface hit along forward or 600 ahead) and `"Edit in world"` (cuts `Target` at first surface hit).
   - Cancels draft if free camera is off.
   - In pointer handling: ignores brushes while draft is active; left-clicking within 16 px of `Source` or `Target` selects and drags it over level surfaces (with `ps2xLampsGetPlaceHeight()`), and clicking elsewhere on the level moves the selected handle there.
   - Emits the draft as a real beam in `u.beamPosLen`/`beamDirWidth`/`beamColor`/`beamExtra` (skipping `editIndex`, respecting `kRdMaxBeams`, and showing even when `showBeams` is off or it is the only beam).
   - Added `beamDraftSrc`, `beamDraftDst`, `beamDraftParam` at the end of `EnhFxUniforms` and updated `static_assert` to `(6 * 16 + 527 * 4) * sizeof(float)`.
4. **Shader Overlay (`shaders/fx_effects.frag`)**:
   - Added matching `uBeamDraftSrc`, `uBeamDraftDst`, `uBeamDraftParam` uniforms.
   - Skips the generic saved-beam marker for the draft slot and draws the draft overlay: Source-to-Target centre line, 4 edge lines, start/middle/end rings using `bWidth * (1 + bSpread * sNorm)` (fainter when behind scenery, not hidden), bright ring at Target, and Source/Target handles with the selected handle highlighted.
5. **F1 Panel (`src/lib/ps2_debug_panel.cpp`)**:
   - Added `"Edit in world##beam"` button for a selected saved beam.
   - While a draft is active, shows sliders for colour, intensity, width, spread, `"Stop at target"`, and length, plus `Confirm`/`Cancel` buttons and a single-line control summary.

## Verification
- Code review only (no build or game run per task instructions). Checked all types, uniform block layout (`static_assert`), and function signatures across all modified files.

STATUS: DONE
