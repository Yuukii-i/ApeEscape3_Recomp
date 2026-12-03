# Task T7: water caustics / light refraction outside the water (cave walls, ceilings, shore walls)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T7.md, task id T7.
Today caustics are drawn only on the sea floor inside shaders/water_surf.frag. Reuse that same wavy light-line function.
1. Add a screen space pass (in fx_effects.frag or a small new pass next to the water pass in rd_water_vk.inc) that
   reconstructs the world position of every opaque pixel from depth. For surfaces within `water.cauheight` (default 90) units
   above the local water surface height (the water height map exists since W4c) and within `water.caureach` (default 400) units
   horizontally of water, add animated caustic light: pattern from the wave gradient, brightness fading with height above
   the water and with distance from the water edge, brighter on surfaces facing down/sideways toward the water.
2. Submerged opaque geometry seen through the water (cave floor/walls below the surface) keeps its existing behaviour.
3. Only in zones with water.on = 1. Settings water.caustout (0..2, default 0 = off), water.cauheight, water.caureach,
   water.causcale. F1 sliders in the Water group.
4. Respect shadows: multiply by the existing shadow term if it is available in fx_effects, else skip.
