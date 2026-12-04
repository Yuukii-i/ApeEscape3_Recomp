Task T86

## Summary of Changes (`.cpp` only, `// FIX-T86`, no header changes)

1. **Display VBlank Thread & Mode State ([ps2_sdl_platform.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp))**
   - Added a Windows-only `displayVblankThreadMain` (`IDXGIOutput::WaitForVBlank`, linked via `#pragma comment(lib, "dxgi.lib")`) started in `ps2xSdlInit` and joined in `ps2xSdlShutdown`.
   - Searches all DXGI adapters/outputs (`CreateDXGIFactory1` -> `EnumAdapters1` -> `EnumOutputs`) to match the `HMONITOR` of the SDL window (`SDL_PROP_WINDOW_WIN32_HWND_POINTER` / `MonitorFromWindow`, with `MonitorFromPoint` fallback). Re-selects on `SDL_EVENT_WINDOW_DISPLAY_CHANGED`, `ps2xSdlSetFullscreen`, or `WaitForVBlank` failure.
   - Measures QPC vblank intervals over a 120-sample ring buffer, computing `measuredRefreshHz`, `stdevMs`, and a filtered period (`0.98/0.02` EMA) + PLL-filtered phase (`0.1` gain).
   - Evaluates mode (`LOCKED` vs `FREE`):
     - `PS2X_SYNC_DISPLAY`: unset/`1` = auto, `0` = off (today's behaviour, `disp` telemetry still collected), `free` = no software pacing wait and no lock (for VRR).
     - Locks only on Windows + SDL/Vulkan when framegen (`ps2xRdInterpActive()` / `g_sdl.fsrSwapchain`) is inactive, `N = round(R / 60) >= 1`, `|R / N - 60| <= 0.6 Hz`, `stdevMs < 1.0 ms` over 120 samples, and no vblank stall (`> 100 ms` -> `FREE`).
   - Logs `[sync] mode=locked|free R=<Hz> N=<n> game=<Hz> why=<reason>` on every state/parameter change.
   - Tracks per-second `disp n`, `p0/p1/p2+` (game-frame swaps per `N`-vblank slot), and swap-to-vblank margin `p5/p50` (ms).

2. **Display-Locked Guest VBlank Deadlines ([EeScheduler.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp))**
   - In `EeScheduler::processDueDeadlines()`, when `LOCKED` on Windows SDL, guest `VBlankStart` host deadlines use `N * filteredPeriodTicks` (guest `deadlineCycle + kVBlankPeriodCycles` is unchanged) and phase-slew (clamped to `+-0.15 ms` per frame) toward `displayVblank + 3.0 ms` on fixed-parity `N`-vblank slots.
   - Preserves pause (`g_ps2xPause`), resync after loading/stalls, and `PS2X_VBLANK_HOSTLOCK=0` turbo/fast paths; never blocks `GameThread` on `WaitForVBlank`.
   - Publishes the fired guest vblank QPC to `g_ps2xSyncGuestVblankQpc`.

3. **Display-Locked Pacer & `[cad]` Telemetry ([ps2_runtime.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp))**
   - `paceBeforeSwapSdl`: skips software pacing wait when `PS2X_SYNC_DISPLAY=free`; when `LOCKED`, targets `g_ps2xSyncGuestVblankQpc + A` where `A = clamp(8.5, 4.0, slotPeriodMs - 7.5)` ms (`~11.5 ms` after vblank at 60 Hz, leaving `>= 4 ms` before the next display vblank). Late frames swap immediately; existing resync/max-wait rules are preserved.
   - Extended the 1 s `[cad]` log line with `| disp n=%u p0/p1/p2+=%u/%u/%u margin p5/p50=%.2f/%.2f`.
   - Added `ps2xCadenceSyncHudGet` for the debug panel.

4. **Cadence HUD Line ([ps2_debug_panel.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp))**
   - Extended the cadence HUD line in `PS2DebugPanel::draw` to show `| LOCK/FREE N=<n> <gameHz>Hz  disp p0=<p0> p2+=<p2+>`.

## Audio Path Analysis ([ps2_spu2_audio.cpp](file:///c:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_spu2_audio.cpp))

- **Default mode (`isSpu2WallclockMode() == true`, `PS2X_SPU2_GUESTCLOCK != 1`)**: `mixerThreadMain()` mixes 256-frame blocks on host wallclock to keep the 4096-frame ring buffer filled to `kTargetFillFrames` (2560 frames = 53.3 ms), while the SDL/raylib audio callback drains at 48 kHz. A `+-1%` shift in guest vblank rate does not grow or starve the audio queue.
- **Guest-clock mode (`PS2X_SPU2_GUESTCLOCK=1`)**: `ps2xSpu2GuestVblank()` previously mixed a fixed `48000 * 1001 / 60000` (~800.8) frames per guest vblank. At `60.6 Hz` (+1.1%) or `59.4 Hz` (-0.9%), the 4096-frame ring buffer would overflow/drop chunks or underrun within seconds. Added a bounded proportional drift correction (`+-1..8` frames/vblank when `ringReadableFrames()` leaves `kTargetFillFrames +- 256` frames) to keep the queue centered without overflow or starvation.

## Threads

- **Main / Present thread**: runs `PS2Runtime::run` present loop, `paceBeforeSwapSdl`, Vulkan submission/present, and `cadTick1s`.
- **GameThread**: runs `EeScheduler::run()` (EE execution + `processDueDeadlines()`); never blocks on DXGI `WaitForVBlank`.
- **DisplayVBlank thread** (new, Windows SDL only): runs `displayVblankThreadMain()`, calling `IDXGIOutput::WaitForVBlank()`, recording QPC timestamps, updating filtered period/phase/stdev, and evaluating `LOCKED`/`FREE` state.
- **SPU2 mixer thread**: runs `mixerThreadMain()` in `ps2_spu2_audio.cpp`.
- **PresentLatch / FT3 / AN1 watcher threads**: existing optional/async worker threads, unchanged.

## Behaviour at 120 Hz and 144 Hz

- **120 Hz** (`R = 120.00 Hz`): `N = round(120 / 60) = 2`, `R / N = 60.00 Hz`, `|R / N - 60| = 0.00 <= 0.6 Hz`. When steady (`stdev < 1 ms`), mode becomes **LOCKED** (`N=2`, `game=60.00 Hz`). Guest vblank fires every 2nd display vblank (fixed parity) at `displayVblank + 3.0 ms`, and the pacer swaps at `guestPhase + 8.5 ms` (`~11.5 ms` after the slot's first display vblank, `~5.17 ms` before the next slot's display vblank).
- **144 Hz** (`R = 144.00 Hz`): `N = round(144 / 60) = 2`, `R / N = 72.00 Hz`, `|72.00 - 60.00| = 12.00 > 0.6 Hz`. Mode stays **FREE** (`why=rate`), keeping today's 60.00 Hz guest vblank and 60.00 Hz software pacer so game logic is never sped up beyond 1%.

## Verification

- Build and runtime execution were not run because shell/terminal commands are disabled in this headless run.

STATUS: DONE
