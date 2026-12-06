Task T104

Part A (Cache keys):
- PS2Recomp/ps2xRuntime/src/lib/render/rd_bounce.cpp: removed layoutHash and matrixHash from computeBounceCacheKey; bumped BounceCacheHeader::version and kBounceCacheVersion to 2.
- PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc: removed layoutHash and matrixHash from water cache key; bumped WaterCacheHeader::version and kWaterCacheVersion to 2.

Part B (Level-start hold):
- PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp: added PS2X_LEVEL_HOLD (default 1) per-level-entry hold coordinator (2 consecutive guest frames < 100 ms, or deferred until decode succeeds), skipped 300 ms stability wait while held, 1.5 s noscenery release, 5 s hard timeout, 0.2 s post-release fade timer, and [hold] begin/end logging.
- PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp: paused guest VBlankStart while ps2xLevelHoldActive() (with m_stopRequested exit and existing no-burst nextHost clamp).
- PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp: kept shouldPresent active while held, ticked ps2xLevelHoldTick, and called ps2xLevelHoldShutdown before joining gameThread.
- PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc, rd_water_vk.inc, rd_gfx_vk.cpp: tracked sun/water/bounce/scenery GPU readiness via ps2xLevelHoldQueryReady, presented black while held, and faded in over 0.2 s after release.

Note: no build/runtime test was run (shell commands forbidden by task instructions).

STATUS: DONE
