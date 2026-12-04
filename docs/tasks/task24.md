# Task T24: real rain (3D drops, splashes, growing wetness, puddles that fill) replacing the flat rain overlay
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T24.md, task id T24. Uses T12 (weather type/intensity API),
T22 (ground reflection), T23 (pools); if pools do not exist skip the puddle part and say so. Files: fx_effects.frag (old rain/wet
code from T12), a new pass in rd_enhance_vk.inc or rd_water_vk.inc, shaders rain.vert/rain.frag, rd_enhance.h, ps2_debug_panel.cpp.
User: current rain is "a flat 2D texture in front of you", must be real rain like in other games.
1. Rain drops: remove the screen-space rain streak layers. New pass with a pool of 6000-12000 instanced streak quads in a box
   around the camera (about 60 x 40 x 60 units, recycled when out of the box, spawned from above, lifetime by fall time), world
   space positions, velocity down + wind (use weather wind), billboarded around the velocity axis, length from velocity and
   exposure (motion-streak), thin soft alpha, depth TESTED against the scene depth (hidden behind walls/rooftops) and hidden under
   shelter: use a coarse top-down depth/occlusion height map (rendered from above or from scenery bounds, 512x512, refreshed
   when the camera moves 50 units) so no rain falls indoors/under roofs. Near drops larger and brighter, far ones fade; lit by
   sky/ambient colour (brighter when the sun is behind them). Generate on the GPU (vertex shader from instance id + time hash), no
   CPU per-drop work.
2. Splashes: where drops end (the scene surface below), draw tiny crown sprites + expanding ring decals (0.2-0.6 s) using the same
   hash/instance trick with the depth buffer to find the ground, only within 25 units of the camera; on pools and the sea inject
   small impulses into the ripple height field so real rings appear.
3. Wetness over time: global `wet` 0..1 that rises while raining (wetrise per minute setting) and dries slowly after (dryspeed),
   persisted for the session. It darkens/saturates surfaces, raises gloss (feeds `ref.base` through the weather layer, so the T22
   SSR shows puddle-like sheen), tints specular, and is faster on up-facing surfaces (normal from depth), plus a faint mist/fog
   increase and sun shaft reduction already in T12.
4. Puddles: for each T23 pool with fillspeed > 0, raise `fill` toward `fillmax` while it rains (rain intensity * fillspeed) and
   lower it when dry (evaporation setting), in the runtime state only (do not overwrite the saved fill unless "Save for zone").
5. Camera feel: slight water droplets on the lens are NOT wanted. Keep the old rain only as fallback when the new pass is off.
6. Settings (SETTING_FIELD, global weather section; F1 "Weather" group): rain.density, rain.length, rain.speed, rain.width, rain.splash,
   rain.wetrise, rain.dryspeed, rain.shelter (on/off). Cost target under 0.6 ms GPU.
