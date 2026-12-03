# Task T14: reflective ground (wet stone vs dry sand) with a paintable gloss mask
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T14.md, task id T14.
We already have screen space reflections in the water pass (traceReflection in shaders/water_surf.frag). Reuse the idea for
ordinary ground.
1. In fx_effects.frag (or a new pass): for up-facing opaque pixels (normal from depth) march a screen space reflection (steps
   from a setting), fresnel weighted, faded at screen edges, sky colour on a miss. Strength = gloss(x,z) * ref.strength.
2. gloss comes from a paintable map: 256x256 R8 over the level bounds, saved beside the other zone files as a raw
   `<zone>.gloss` file written and read only by our code (no game data), with an F1 "Gloss paint" brush (radius, strength, paint,
   erase, fill; a "wet shore" preset using the coast distance map from the water system when available). Also `ref.wetdark`
   darkening for wet areas and `ref.rough` blur of the reflection.
3. Settings ref.on (default 0), ref.strength, ref.fresnel, ref.steps, ref.rough, ref.wetdark.
4. Debug view 12 shows the gloss map (extend the clamp in ps2x_config.cpp ps2xEnhanceSetDebugView to 12).
