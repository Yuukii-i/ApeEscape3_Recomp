Task W3f

Fixed the `RdWaterVkState::operator=` compile error (`C2280`) in `rd_water_vk.inc` by moving `buildMtx`, `buildThread`, `buildGen`, and `completedBuild` out of `RdWaterVkState` into file-scope statics (`FEAT-WATER3f`). Note: per task constraints, the project was not built or run.

## Changes

- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`
  - Moved `WaterPendingMapBuild`, `s_waterBuildMtx`, `s_waterBuildThread`, `s_waterBuildGen`, and `s_waterCompletedBuild` to file-scope statics next to `s_water`, keeping `RdWaterVkState` assignable for `s_water = RdWaterVkState{};`.
  - Updated `waterDestroy()` to increment `s_waterBuildGen`, join `s_waterBuildThread`, and clear `s_waterCompletedBuild` under `s_waterBuildMtx` before resetting Vulkan resources and `s_water` (`uploadedLayoutHash = 0`).
  - Verified `<atomic>`, `<mutex>`, and `<thread>` are included in `rd_gfx_vk.cpp`.

STATUS: DONE
