Task T6

## Files and changes
- [rd_enhance.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h): Added `water.react` (default `0.6f`), `water.reactsize` (default `1.0f`), and `water.reactfoam` (default `0.7f`).
- [rd_enhance_profile.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp): Added `SETTING_FIELD` entries for `water.react`, `water.reactsize`, `water.reactfoam`.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added F1 sliders `Char react`, `React size`, `React foam` in `group("Water")`.
- [water_ripple.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/water_ripple.frag), [CMakeLists.txt](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/CMakeLists.txt): Added 512x512 damped wave equation + wake foam fragment shader (`R16G16B16A16_SFLOAT`) and CMake `glslc` build/copy rules.
- [rd_water_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc): Added 512x512 ping-pong ripple pass following the player character (`ps2xSceneryGrassPushers`, snapped to integer texels), active only when `water.on` and within 6 units of local water surface height (`cpuWh`), injecting speed-scaled foot disturbances, landing/jump ring impulses, and wake foam; bound at `binding = 9`.
- [water_surf.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/water_surf.frag): Sampled `uRippleTex` (binding 9) to bend water normals and add foam on steep ripples and wake trails.

## How to test in game
1. Enable `Water on` in F1 -> Graphics -> Water and walk/run/jump into shallow water.
2. Verify ripples, expanding landing rings, and wake foam follow the character and stay anchored in world space.
3. Adjust `Char react`, `React size`, and `React foam` sliders; verify turning `Water on` off disables the reaction pass completely.

## Settings names
- `water.react`, `water.reactsize`, `water.reactfoam`

## Not done
- Optional splash droplet particles (no existing particle system path to reuse; skipped per task instructions).
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
