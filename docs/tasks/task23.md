# Task T23: water areas everywhere (puddles, ponds, small channels) placed by the user
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T23.md, task id T23. Needs T22 (ps2xPickGround, gloss/SSR
for ground); if `ps2xPickGround` does not exist, STOP with STATUS: BLOCKED - T22 missing. Reuse the water look from rd_water_vk.inc.
Goal: user-defined shallow water on any ground (forest grooves, ponds, rain puddles). Not swimmable, purely visual + reactive.
1. Data: `<zone>.pools.ini` (loader style as rd_lamps.cpp, hot reload). Entries `[pool]`: shape (0 ellipse, 1 polygon of up to 16
   points, 2 channel = polyline of up to 16 points with width), centre/points in world XZ, `y` (surface height), `depth` (max depth for
   colour, default 3), `edge` (soft edge, default 3), `fill` 0..1 (current fill level: 0 dry, 1 full), `fillmax`, `fillspeed`
   (units/s used by T24 rain), `flow` (flow speed for channels, 0 = still), `tint`, `ripple` (0..1). Max 48 pools.
2. Rendering (screen space, in fx_effects.frag or a new pass in rd_water_vk.inc after opaque, before DoF): reconstruct world pos of
   each opaque pixel; coverage = pool mask(x,z) * smoothstep on (poolSurfaceY - groundY) where poolSurfaceY = y - depth*(1-fill)
   (the water level rises with fill and the shape grows to follow the terrain slope, so a puddle fills naturally). Covered pixels:
   darken ground by depth (wet), tint, gloss ~1 (use the T22 SSR reflection result, strength by fill), animated fine normal ripples,
   edge foam-free wet rim (darker ring), channels scroll their normal map along the polyline direction by flow.
3. Reactivity: sample the existing ripple height field window (T6/T19/T21 `water ripple`) so character steps/jumps make rings in pools
   inside the window (inject disturbances when the character is inside a pool and moving), plus small splash droplets from the
   existing splash system. Pools do not need their own simulation.
4. Editor (F1 group "Pools"): list, add (ellipse at the mouse ground pick with default radius 12), add polygon points by clicking the
   ground with LMB (Enter/button to finish), channel mode with width slider, select/move/delete, sliders for y (auto from the pick,
   +/- nudge), depth, edge, fill, fillmax, fillspeed, flow, ripple, tint. Gizmo: outline on the ground. Save for zone / reload.
5. Settings: pools.on (default 0), pools.strength; debug view 14 shows pool coverage (extend the clamp to 14).
