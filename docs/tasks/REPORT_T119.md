Task T119

## Summary
Gated unfinished graphics enhancement controls in the F1 debug panel and the F2 free camera hotkey behind `PS2X_DEV_UI=1` (checked via `devUiEnabled()`, which caches `std::getenv("PS2X_DEV_UI")` and returns `true` only when it is exactly `"1"`).

## Files Modified
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp` (marked `// FIX-T119`)
  - Added `static bool devUiEnabled()` at lines 2842-2849.
  - Wrapped the enhancement controls in `drawDisplayTab()` (lines 2943-2981) with `if (devUiEnabled())`.
  - Gated the `"Graphics tools"` tab item (line 3295) with `devUiEnabled() && ImGui::BeginTabItem("Graphics tools")`.
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp` (marked `// FIX-T119`)
  - Added `bool devUiEnabled()` in the anonymous namespace (lines 1790-1797).
  - Gated the `SDL_SCANCODE_F2` free camera toggle handler (line 1857) with `devUiEnabled() && ...`.

## What Is Hidden (when `PS2X_DEV_UI` is not `"1"`)
- The entire `"Graphics tools"` tab in the F1 Settings panel.
- In the `"Display"` tab (`drawDisplayTab`):
  - `"Enhanced graphics"` checkbox
  - `"Enhanced debug view"` combo box
  - `"Free camera (F2)"` separator and state/position/speed readout
  - `"Frame generation"` combo box, status text, and `"Save to ps2x.ini and restart to change. Needs renderer = new."` note
- Hotkey: `F2` no longer toggles free camera when `PS2X_DEV_UI` is not `"1"`.

## What Stays Visible in the Display Tab
- `"Aspect"` combo
- `"Widest widescreen"` combo
- `"HUD position"` combo
- `"Render scale"` slider and `50%` / `100%` / `150%` / `200%` quick buttons
- `"Fullscreen (F11)"` checkbox
- `"VSync"` combo
- `"Window pixels"` and `"Render target pixels"` readouts
- `"MSAA"` readout
- `"Save to ps2x.ini"` button and status (still preserves existing `ps2x.ini` enhanced/framegen/weather values via `ps2xGfxSaveIni`)
- Aspect/cap/HUD disabled note
- `"Controllers"` and `"Debug"` tabs remain visible.

## Free Camera Env Switch & Other Enhancement Keys
- **Free camera env switch**: `PS2X_FREECAM` (checked in `ps2xFreeCamEnabled()` in `PS2Recomp/ps2xRuntime/src/lib/dev/free_cam.cpp` lines 190-197) disables free camera when set to `"0"`. That behaviour is preserved: even with `PS2X_DEV_UI=1`, `PS2X_FREECAM=0` still keeps free camera disabled and `ps2xFreeCamToggle()` returns early.
- **Other keys in `ps2_sdl_platform.cpp`**:
  - `L`, `B`, `G`, `H`, `[`, `]`, `1`-`7`, `T`, `V`, `C`, `J`, `N`, `M`, `O`, `R`, `F`, `P`, `Ctrl+Z`, `Ctrl+Y` (lamp/beam/mist/grass/sun tools) all require `ps2xFreeCamActive()`, so they cannot be triggered when `F2` is gated off.
  - `F3` toggles the performance HUD (`ps2xPerfHudToggle()`), `F6` toggles `ps2xRdOrderToggle()`, `F11` toggles fullscreen, and `F1` toggles the Settings panel. No other standalone key in `ps2_sdl_platform.cpp` switches a graphics enhancement on.

STATUS: DONE
