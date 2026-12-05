Task T101
Files: rd_scenery.cpp, rd_water_vk.inc, rd_gfx_vk.cpp, rd_bounce.cpp (no .h edits, no shell/build run).
A (rd_scenery.cpp): workerLoop now polls every 100 ms after a stage change (woken immediately on name change) and publishes once layoutHash is stable for >=300 ms, independent of PS2X_READY_LOG. After 5 s published and unchanged it returns to 1000 ms two-matching-checks cadence; later layout changes still republish.
B (rd_scenery.cpp, rd_water_vk.inc, rd_gfx_vk.cpp): when settings.water.on replaces game water, original sea/foam suppression waits until waterDraw() executes vkCmdDrawIndexed (seaon) for the active (stageSeq, scnGen), reset on stage change. ps2xHideGameWater() alone is unchanged. No deadlock: rdSceneryDecode restores hidden Y and waterEnsureGeometry/waterDraw do not depend on originals being hidden.
C (rd_bounce.cpp): runBakeJob splits probes in 64-probe chunks across clamp(hc-2, 1, 8) threads at THREAD_PRIORITY_BELOW_NORMAL, deterministic per-probe, with per-chunk job/stop checks and full thread join before return/shutdown.
D (report):
1. Neither waits on the other: both ps2xBounceUpdate (s_bounce.worker) and waterEnsureGeometry (s_waterBuildThread) start independently from ps2xSceneryCurrent() after scenery_publish.
2. First-time ~350 ms gap after water_map_applied/seaon is synchronous render-thread setup in waterDraw(): 4x 2048x2048 R32F staging/images (64 MB memcpy), waterEnsureSurfacePass + waterEnsureDebugPipeline (render targets + ~7 Vulkan pipelines), and CPU generation of 512x512 mipmapped sparkleTex (Voronoi) and waveTex (Perlin).
STATUS: DONE
