Task T13

Summary:
Implemented reactive snow and sand ground trails using a 1024x1024 R16F character-following height field, colour/normal masking, depression/rim shading, fluffy snow sparkle, and F1 "Ground reaction" controls (default off).

Changes:
- Settings & Profile:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: Added `Ground` settings struct (`type=0`, `depth`, `recover`, `size`, `sparkle`, `masklum`, `masksat`, `maskhue`) under `RdEnhanceSettings`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: Registered `ground.type`, `ground.depth`, `ground.recover`, `ground.size`, `ground.sparkle`, `ground.masklum`, `ground.masksat`, and `ground.maskhue`.
- 1024x1024 R16F Trail Pass:
  - `PS2Recomp/ps2xRuntime/shaders/ground_trail.frag`: Added fullscreen ping-pong trail update shader (texel-aligned scroll re-alignment over a 600-unit window, soft foot stamp stronger when moving, slower snow recovery vs faster sand recovery).
  - `PS2Recomp/ps2xRuntime/CMakeLists.txt`: Added `ground_trail.frag.spv` compile and copy rules.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Added `1024x1024 R16_SFLOAT` ping-pong targets, `enhRunGroundTrail(...)` driven by `ps2xSceneryGrassPushers` character position (same source as DoF character focus and T6 ripples), `ground0`/`ground1`/`groundMask` in `EnhFxUniforms`, `enhAnyEffect` update, and `uGroundTrail` bound at binding 25.
- Ground Shading & Snow Sparkle:
  - `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: Added `uGround0`, `uGround1`, `uGroundMask`, and `uGroundTrail` (binding 25); masked upward-facing pixels by depth-reconstructed normal and snow/sand colour thresholds, shaded trail depressions with sun-lit rims and snow/sand tinting, and added fluffy snow brightening + sparkle noise. Note: kicked-up footstep particles were skipped because no generic particle emitter path exists in the renderer.
- F1 Debug Panel:
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added `"Ground reaction"` group (type combo, depth, recover, size, sparkle, and mask threshold sliders).

STATUS: DONE
