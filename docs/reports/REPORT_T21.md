Task T21

Summary:
Fixed the near-water pale disc / blobby goo and splash droplet artifacts, removed the far-sea hexagon net and dark reflection smudges, and replaced the far ocean with a 3-cascade CPU Tessendorf FFT ocean (`N=128`, patches `400`, `1700`, `7000`).

Changes:
- Settings, Defaults & Debug View 13:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h` & `rd_enhance_profile.cpp`: Tuned defaults (`water.react=0.35`, `reactdisp=0.45`, `reactfoam=0.45`, `splash=0.5`) and added `water.wind`, `water.winddir`, `water.farfoam`.
  - `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`: Extended `ps2xEnhanceSetDebugView` clamp from `12` to `13`.
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added `Ocean wind`, `Ocean wind dir`, `Far foam`, and `Debug view 13 (Ripple/Foam)` controls under `"Water"`.
- Part A — Clean Ripple Sim & Translucent Splash Droplets:
  - `PS2Recomp/ps2xRuntime/shaders/water_ripple.frag`: Removed standing-still constant impulse (injects only when moving `speedNorm > 0.05` or on impact), tightened height range (`[-0.45, 0.45]`), and restricted foam generation to breaking slopes, impact crown rings, and fast wake edges.
  - `PS2Recomp/ps2xRuntime/shaders/water_splash.frag`: Replaced opaque additive blob with soft translucent sphere shading (`alpha 0.25-0.6`, blue-white tint, bright rim, tiny specular highlight).
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`: Switched splash pipeline to alpha blending (`SRC_ALPHA, ONE_MINUS_SRC_ALPHA`), tuned spawner (`0.4-1.5` radius, `20-60` per impact in a narrow fan, `0.4-0.8s` life, never while standing still).
- Part B — 3-Cascade CPU Tessendorf FFT Ocean & Far Shading Fixes:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`: Added `#include <condition_variable>`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`: Implemented background-thread iterative radix-2 2D IFFT (`N=128`, 3 cascades `400/1700/7000` units, Phillips spectrum + `sqrt(g*k)` dispersion), packed `(height, dx, dz, Jacobian foam)` into double-buffered `RGBA16F` textures uploaded and bound at bindings `10`, `11`, `12` with repeat+linear sampling.
  - `PS2Recomp/ps2xRuntime/shaders/water_surf.frag`: Added `uOcean0..2` sampling with footprint-filtered cascades, 2-step ray hit refinement, Jacobian whitecaps, GGX sun glitter, turquoise subsurface, exponential aerial perspective; masked seabed light net out where `waterDepth > 15` or `shoreD > 150`; clamped SSR fallback and faded SSR out beyond `150` units from shore; added debug view `13` visualization.

Verification:
- Checked brace balance (`diff = 0`) across all 8 modified files.
- Verified `WaterSurfUniforms` (`2` `mat4` + `17` `vec4`) matches `rd_water_vk.inc` `static_assert`.

STATUS: DONE
