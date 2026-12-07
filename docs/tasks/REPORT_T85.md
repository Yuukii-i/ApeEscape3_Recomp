Task T85
Implemented frame cadence probe (`// PROBE-T85`) in `.cpp` files only (no header changes, no `recomp_source` edits, no behaviour changes).

## Changes
- [ps2_runtime.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp):
  - Added `ps2xCadenceEnabled()` (active when `PS2X_PERFHUD=1`/`true`, `PS2X_CADENCE=1`/`true`, or `PS2X_CADENCE_CSV` is non-empty; negligible cost otherwise), `ps2xCadenceActive()`, `ps2xGetPacerHz()`, `ps2xCadenceMark()`, `ps2xCadenceHudGet()`, and thread-safe `CadenceState` protected by `std::mutex`.
  - Hooked `0x0051E198` override entry (`cadOnGameFrame`) to record host time, VBlank tick delta buckets (`0,1,2,3,4+`), host ms since previous call (`gms`), and guest half-rate active byte `0x00784A70`.
  - Hooked new-present-seq point (`cadOnPresent`) to record host ms between presents (`pms`), game frames since previous present (`rep`=0, `one`=1, `skip`=2+), and append buffered CSV rows (`t_ms,present_ms,game_frames_since_last,last_vbl_delta,half,mark`) when `PS2X_CADENCE_CSV` is set.
  - Added `cadTick1s(now)` in the main loop to log `[cad] t=%.1f game=%u vbl %u/%u/%u/%u/%u half=%u gms %.2f/%.2f/%.2f | present=%u rep=%u one=%u skip=%u pms %.2f/%.2f/%.2f` every 1 s, update HUD stats, and flush the CSV buffer; added `cadShutdown()` on exit.
- [ps2_sdl_platform.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp):
  - Added `logCadenceDisplayInfo()` called at `ps2xSdlInit` startup and on `SDL_EVENT_WINDOW_DISPLAY_CHANGED`, logging `[cad] display <id> refresh=<Hz> (<num>/<den>) (SDL current mode) present=<mode> pacer=<Hz>Hz` using `SDL_GetCurrentDisplayMode` (`refresh_rate_numerator`/`denominator` when available).
  - Checked `F9` and found it already used (`PROBE-AN1b` `an1F9` in `ps2_sdl_platform.cpp`; `FEAT-PA1`/`C312` pause and RAM dump in `ps2_runtime.cpp`). Used free key **F12** (`SDL_SCANCODE_F12`) in `pollSdlEventsNow()` to call `ps2xCadenceMark()` and log `[cad] MARK <n> t=<s>` immediately.
- [ps2_debug_panel.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp):
  - Added second perf HUD line `"game %u  slow %u (d2+)  half %u  rep %u  skip %u"` in `PS2DebugPanel::draw` via `extern` `ps2xCadenceActive()` / `ps2xCadenceHudGet()`.

## Hook Threads
- `0x0051E198` (`cadOnGameFrame`): **GameThread** (EE scheduler thread).
- Present point (`cadOnPresent`), 1 s logger/CSV flusher (`cadTick1s`), SDL display & F12 mark handler (`logCadenceDisplayInfo`, `ps2xCadenceMark`), and ImGui perf HUD (`PS2DebugPanel::draw` / `ps2xCadenceHudGet`): **Main thread** (host render/event loop).

## Build / Run
- Not built or run (shell/terminal commands disabled in headless mode).
STATUS: DONE
