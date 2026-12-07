Task T14

Summary:
Implemented reflective ground (screen-space reflections on up-facing surfaces, Fresnel weighting, roughness blur, and wet darkening) driven by a 256x256 R8 paintable gloss mask persisted as `<zone>.gloss`, with F1 "Gloss paint" brush, "Wet shore" preset, and debug view 12.

Changes:
- Settings & Debug View Clamp:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: Added `Ref` settings struct (`on=false`, `strength`, `fresnel`, `steps`, `rough`, `wetdark`), `RdGlossBrush`, and gloss mask APIs (`ps2xGlossBrushGet`, `ps2xGlossBrushSet`, `ps2xGlossFill`, `ps2xGlossPresetWetShore`, `ps2xGlossSave`, `ps2xGlossUnsaved`).
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: Registered `ref.on`, `ref.strength`, `ref.fresnel`, `ref.steps`, `ref.rough`, and `ref.wetdark`.
  - `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`: Extended `ps2xEnhanceSetDebugView` clamp from 11 to 12.
- 256x256 R8 Gloss Map, Brush & Wet Shore Preset:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`: Retained CPU shore distance grid (`cpuShoreDist`) and added `waterCopyShoreGrid(...)`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Added `256x256 R8_UNORM` gloss texture + staging upload, `<zone>.gloss` raw binary load/save over level bounds, free-cam LMB brush painting/erasing, `ps2xGlossFill` / `ps2xGlossPresetWetShore`, `ref0`/`ref1`/`glossBounds` in `EnhFxUniforms`, `enhAnyEffect` update, and `uGlossMap` bound at binding 26.
- Ground SSR, Wet Darkening & Debug View 12:
  - `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: Added `uRef0`, `uRef1`, `uGlossBounds`, and `uGlossMap` (binding 26); implemented debug view 12 gloss visualization, wet darkening (`ref.wetdark`), and screen-space reflection marching with binary refinement, viewport edge fade, sky fallback, 5-tap roughness blur (`ref.rough`), and Fresnel weighting.
- F1 Debug Panel:
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added `"Reflective ground"` group, debug view 12 toggle, and `"Gloss paint"` brush controls (active toggle, mode, radius, strength, Paint/Erase/Fill/Clear buttons, `"Wet shore preset"`, and `"Save .gloss"`).

STATUS: DONE
