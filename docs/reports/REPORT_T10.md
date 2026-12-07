Task T10

Summary:
Implemented the Time of Day core system with non-destructive per-frame lighting/atmosphere adjustment layer, night lamp scaling/`night=1` support, stylised night sky with stars and moon, and F1 "Time of day" controls.

Changes:
- Settings & Profile:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: Added `Tod` settings struct (`on`, `hour`, `moonlight`, `northyaw`, `lampnight`) under `RdEnhanceSettings`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: Registered `tod.on`, `tod.hour`, `tod.moonlight`, `tod.northyaw`, and `tod.lampnight` INI fields.
- Lamps (`night=1` & night scaling):
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h`: Added `nightOnly` flag to `RdLamp` and `RdAttachedLamp`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp`: Parsed and preserved `,night=1` on `lamp=` and `attach=` entries in `*.lights.ini` (leaving unflagged lamps unchanged).
- Adjustment Layer & Uniforms:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Added `enhApplyTodLayer(...)` applied to a local copy of `RdEnhanceSettings` each frame in `enhApplyEffects` (never written back to INI): sun elevation/azimuth from `tod.hour` + `tod.northyaw`, warm-to-white sun color (or cool moonlight at night), 4-keyframe (0:00, 6:00, 12:00, 18:00) world tint/brightness/sky/fog/exposure/saturation blend, `tod.lampnight` scaling and `nightOnly` lamp gating, `enhAnyEffect` update, and `todSky`/`todMoonDir` in `EnhFxUniforms`.
- Stylised Night Sky:
  - `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: Added `uTodSky` and `uTodMoonDir` to `Settings`; blended sky pixels toward a stylised dusk-orange-to-deep-blue gradient, twinkling hash-grid cartoon stars, and a glowing moon disc opposite the sun based on darkness (day keeps the game sky; cloud/weather code left untouched).
- F1 Debug Panel:
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added `"Time of day"` group (enable, hour slider with `HH:MM` text, preview speed test, `northyaw`, `moonlight`, `lampnight`) and `"Night only"` checkboxes in lamp editors.

STATUS: DONE
