Task T19

Summary:
Implemented real 1024x1024 height+velocity water physics around characters (swept foot displacement, jump/land crown impulse, Kelvin-like V-wake, reflecting shore boundary, persistent bubbly foam, surface displacement, and instanced splash droplet billboards) and rebuilt the far ocean as a multi-component directional swell heightfield with footprint-filtered chop, GGX sun glitter, subsurface shading, and aerial perspective.

Changes:
- Settings & F1 UI:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h` & `rd_enhance_profile.cpp`: Added `water.reactwave`, `water.reactdamp`, `water.reactdisp`, `water.splash`, `water.swellsize`, `water.swellspeed`, `water.farsun`, `water.farchop`, and `water.farhaze`.
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added sliders for all 9 new T19 parameters under `"Water"`.
- Part A — 1024x1024 Wave Simulation, Persistent Foam & Splash Droplets:
  - `PS2Recomp/ps2xRuntime/shaders/water_ripple.frag`: Upgraded to `1024x1024` height+velocity wave simulation over a 256-unit character-following window with reflecting shore boundary (`uShoreDist`), absorbing window edges, swept foot/body segment impulse scaled by speed & wetness depth, jump/land radial impulse + crown ring, Kelvin-like diverging V-wake, and slow-fading (~4s) persistent foam.
  - `PS2Recomp/ps2xRuntime/shaders/water_splash.vert` & `water_splash.frag`: Added instanced additive soft white-blue splash droplet billboard shaders.
  - `PS2Recomp/ps2xRuntime/CMakeLists.txt`: Added `water_splash.vert.spv` and `water_splash.frag.spv` compile/copy rules.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`: Upgraded `kRippleSize` to `1024`, added 2 simulation sub-steps per frame at fixed `1/120` s dt, texel-snapped 256-unit window, CPU splash droplet pool (up to 128) spawned on entry/exit/impacts/fast movement with gravity and 0.45-0.7s fade, and `WaterSurfUniforms` (`waterParam5`/`waterParam6`).
- Part B — Surface Displacement & Far Ocean Heightfield:
  - `PS2Recomp/ps2xRuntime/shaders/water_surf.frag`: Added 2-step ray/plane hit refinement for both near ripple displacement (`reactdisp`) and far swell horizon silhouettes; clamped ripple slopes + bubbly persistent foam; rebuilt far ocean (`>150` units from shore) with 7 irrational-wavelength directional swell components, deep-water dispersion, domain warp & envelope modulation, 3-octave footprint-filtered chop normals, sunward turquoise subsurface, sparse crest flecks, GGX sun glitter, and exponential aerial perspective haze while preserving the coast inside ~150 units.

Verification:
- Checked brace balance (`diff = 0`) across all 7 modified/created C++ and GLSL files.
- Verified `WaterSurfUniforms` (`2` `mat4`s + `16` `vec4`s) matches `rd_water_vk.inc` `static_assert`.

STATUS: DONE
