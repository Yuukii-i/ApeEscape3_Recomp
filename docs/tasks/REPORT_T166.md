Task T166

## Changes
1. `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`:
   - `ps2_sdl_platform.cpp:106-109`: Defined `g_t166MarkFlicker`, `g_t166MarkBars`, `g_t166FlickerHeld`, and `g_t166BarsHeld` (`// PROBE-T166`).
   - `ps2_sdl_platform.cpp:1891-1900`: Added `SDL_EVENT_KEY_DOWN` handlers (without `!ev.key.repeat` so held repeats are counted) for `SDL_SCANCODE_F10` (increments `g_t166MarkFlicker` and logs `[t166] mark flicker`) and `SDL_SCANCODE_F11` (increments `g_t166MarkBars` and logs `[t166] mark bars`), placed right after the F9 (`T165`) handler.
   - `ps2_sdl_platform.cpp:2270-2275`: Updated `g_t166FlickerHeld` and `g_t166BarsHeld` from `SDL_GetKeyboardState(&numKeys)` at the end of `pollSdlEventsNow()`.

2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - `rd_view.cpp:585-588`: Added `extern` declarations for `g_t166MarkFlicker`, `g_t166MarkBars`, `g_t166FlickerHeld`, and `g_t166BarsHeld` before first use.
   - `rd_view.cpp:967`: Appended CSV header columns `mark_flicker,mark_bars,mark_flicker_held,mark_bars_held` to `logs/cs_frames.csv`.
   - `rd_view.cpp:1062-1063`: Reset `g_t166MarkFlicker` and `g_t166MarkBars` in the `!s_fp` early-return path.
   - `rd_view.cpp:1489-1513`: Exchanged `g_t166MarkFlicker` / `g_t166MarkBars` (delta since previous row, then reset to 0) and loaded `g_t166FlickerHeld` / `g_t166BarsHeld` (1 if physically held else 0), appending them to `csTailBuf` for `cs_frames.csv` rows.

## CSV Columns Appended (`logs/cs_frames.csv`)
- `mark_flicker`
- `mark_bars`
- `mark_flicker_held`
- `mark_bars_held`

Note: No shell/terminal commands or builds were run per instructions.

STATUS: DONE