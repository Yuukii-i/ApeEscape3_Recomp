Task T20

Summary:
Fixed the 3 compile errors in the T19 water splash pipeline creation in `rd_water_vk.inc` (`s_vk.colorFormat`, `s_vk.depthFormat`, and undeclared `samples`).

Changes:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`:
  - Replaced `s_vk.colorFormat, s_vk.depthFormat, samples` in the `s_water.splashPipeline` `buildPipe(...)` call with `VK_FORMAT_R8G8B8A8_UNORM, VK_FORMAT_D32_SFLOAT, splashMsaa` (`useMsaa ? s_vk.msaaSamples : VK_SAMPLE_COUNT_1_BIT`), matching `s_water.surfPipeline` and the render pass it executes in.

Audit:
- Verified all `s_vk.*` members referenced in `rd_water_vk.inc` exist on `RdVkState`.
- Verified `WaterSurfUniforms` (`2` `mat4` + `16` `vec4`), `WaterRipplePush` (`128` bytes, 2 image-sampler bindings), and `SplashPush` (`96` bytes, 1 storage buffer binding) match their shader layouts and bindings.

STATUS: DONE
