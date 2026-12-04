Task T87

Summary of changes (`.cpp` only, marked `// FIX-T87`, no headers or `recomp_source` modified):

1. **VBlank thread priority & wakeup timestamping** (`PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`):
   - `displayVblankThreadMain` sets `THREAD_PRIORITY_TIME_CRITICAL` via `SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL)`.
   - `syncQpcNow()` is captured immediately after `WaitForVBlank()` returns, with no locks held and no logging while waiting. `[sync]` and `[vbl]` log emissions are deferred until after releasing `g_sync.mtx`.

2. **Mode-based nominal refresh rate** (`ps2_sdl_platform.cpp`):
   - Added `queryDisplayConfigRefresh()` using `GetMonitorInfoW` + `GetDisplayConfigBufferSizes` / `QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, ...)` + `DisplayConfigGetDeviceInfo(DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME)` to read `path.targetInfo.refreshRate` (`Numerator / Denominator`) for the window's monitor.
   - Falls back to SDL's `SDL_GetCurrentDisplayMode` rational `refresh_rate_numerator / refresh_rate_denominator` (or `refresh_rate` float), cached on the main thread via `updateSdlDisplayRefresh()`.

3. **240-sample linear fit vblank estimator** (`ps2_sdl_platform.cpp`):
   - Computes `k = max(1, llround(dt / T_nom))` per wake and accepts intervals with `|dt - k * T_nom| < 1.5 ms`; missed vblanks advance `curIndex` by `k` (computed from `lastAcceptedQpc`) without distorting the period.
   - `syncFitPhaseAndPeriodLocked()` performs a 2-pass OLS linear fit of timestamp vs. vblank index over up to 240 accepted samples, rejects outliers above `max(3.5 * MAD, 0.3 ms)`, clamps the fitted period within `+-0.2%` of nominal, and biases phase to the 20th percentile inlier residual.

4. **Lock hysteresis** (`ps2_sdl_platform.cpp`):
   - Tracks acceptance over a 120-interval sliding window (`kHystWindow = 120`). Locks when `>= 80` of the last 120 intervals are accepted, the fit is ready, and nominal rate passes the `N / 0.6 Hz` rule.
   - Unlocks only after 2 seconds continuously below 50% (`< 60` of 120), a stall `> 250 ms`, or a display/mode change (`reselect`). Short disturbances while locked free-wheel on the fitted grid without resetting phase or guest target.

5. **Telemetry & fitted-grid display stats** (`ps2_sdl_platform.cpp`):
   - Logs `[vbl] nominal=<Hz> fit=<Hz> k1/k2/k3+/rej=<counts> resid p50/p95=<ms> late p95=<ms>` once every 5 seconds.
   - Keeps `[sync]` logging on mode/state change only.
   - `ps2xSyncRecordSwap()` and `ps2xSyncTakeDispStats()` compute `disp p0/p1/p2+` and `margin` directly against the fitted vblank grid (`syncAlignedBaseLocked()`).

6. **Guest vblank slew** (`PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`):
   - In `EeScheduler::processDueDeadlines()`, if `nominalNextQpc` is slightly behind `nowQpc` (within 2 slots), it advances by whole `slotTicks` without re-snapping to `alignedBaseQpc`, so phase errors after lock are removed solely by the `0.15 ms/frame` slew.

Note: Build and runtime execution were not run in this headless session (shell commands forbidden by task instructions).

STATUS: DONE
