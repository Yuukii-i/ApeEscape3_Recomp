Task T117
Implemented SDL gamepad selection, persistence, thread safety, and Controllers tab UI.
- `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`: added `input.pad_device` / `PS2X_PAD_DEVICE` load and immediate save to `ps2x.ini` (default `auto`).
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`: keep all SDL gamepads open under `g_padMutex`; added `auto` (last-used with 50%/40% axis hysteresis), `none`, specific pad (`guid|name|serial_or_path` with `auto` fallback while absent), active-pad change logging (`[pad] active=... choice=...`), and `ps2xSdlGetGamepads` / `ps2xSdlRefreshActivePad`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: updated `drawControllersTab()` with the SDL frontend guard, radio list (`Auto`, per-pad name/type/active/live input dot, `(not connected)` when absent, `None`), keyboard note, and `What the game receives` section.
Not compiled or run (no shell/terminal commands permitted).
STATUS: DONE
