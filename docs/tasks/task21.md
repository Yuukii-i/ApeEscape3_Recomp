# Task T21: replace the T19 interaction look and the far sea with real simulated water (FFT ocean + clean ripple sim)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T21.md, task id T21.
Files: rd_water_vk.inc, shaders/water_surf.frag, water_ripple.frag, water_splash.*, rd_enhance*.h/.cpp, ps2_debug_panel.cpp (Water group).
User feedback on T19 (screenshots): the NEAR sea and shore look good and must not change. Problems:
(1) Standing still: a pale flat DISC/plate of white-yellow around the character's feet; moving: the water around the character
    looks like thick goo (blobby, dull) instead of water. The ripple sim must read as clear water with fine rings and a wake.
(2) Far sea: dark smudge patches on the water (like wrong reflection samples or cloud shadow blobs), a visible HEXAGON line net on
    the turquoise mid distance (the seabed caustic/light net must never show on the surface or at distance), a flat repetitive
    look. It must look like a real calm ocean: rolling swell hills, fine chop, no patterns.
## A. Near interaction: fix and re-tune
1. Find and remove the cause of the pale disc (likely the foam/wetness texture or the ripple window writing a filled disc, a
   normal/height clamp, or an ambient/reflection term applied inside the window). Add debug view 13 (extend the clamp in
   ps2x_config.cpp ps2xEnhanceSetDebugView to 13) that shows the ripple height field and the foam texture as colours, so we can see
   what the window contains. The window border must be invisible (fade everything to zero toward its edge).
2. Ripple sim stays a damped wave equation (that IS real simulation), but: height range small (rings are fine and crisp, a few
   percent of a unit scaled by reactdisp), displacement only bends normals + small refraction offset (no big surface bulge, no
   foam blob), foam only on actual breaking spots (impact ring, fast wake edge) with bubbly noise breakup, not a smooth fill.
   Reflect at the shore as before. Defaults after tuning: water.react 0.35, reactdisp 0.45, reactfoam 0.45, splash 0.5.
3. Splash droplets (water_splash.vert/frag + the CPU spawner in rd_water_vk.inc): they currently look like big opaque white
   blobs/balls. Make them small and natural: 0.4-1.5 units radius (random), count 20-60 per impact scaled by speed, thrown up and out
   in a narrow fan with gravity and a short life (0.4-0.8 s), shrinking as they fall, drawn as soft translucent spheres (alpha
   0.25-0.6, bright rim and a tiny highlight, slight blue-white tint), NOT opaque white discs; additive only for the tiny highlight.
   Spawn only on real impacts (entering/leaving water, jumps, fast running), never while standing still. Keep water.splash as the
   amount slider (default 0.5).
## B. Far ocean: real FFT ocean (Tessendorf)
1. CPU, on a background thread: 3 cascades of N=128 (or 256 if cheap) height + slope (normal) fields from a Phillips/JONSWAP
   spectrum, patch sizes about 400, 1700 and 7000 units (incommensurate, so tiling never aligns), wind direction + speed settings,
   calm sea defaults (low amplitude, long wavelength dominant, small chop), time-evolved with the deep water dispersion
   w = sqrt(g k). Use your own iterative radix-2 FFT (no libraries). Update each frame or every 2nd frame; publish via a double
   buffer and upload as RGBA16F (height, dx, dz slope, foam/Jacobian) textures, one per cascade, sampled with repeat + trilinear.
2. water_surf.frag: replace the T19 far sums by the cascades: surface height for the ray hit (2 refine steps, distance faded),
   normals from slopes with pixel-footprint filtering (fade high cascades with distance and raise roughness, so the horizon is
   smooth and not noisy), foam only from the Jacobian (sparse whitecaps on the steepest crests). Fade the whole far ocean in from the
   shore zone (nothing within ~120 units of the coast) and blend into the existing near water.
3. Shading: fresnel with real sky reflection, GGX sun glitter, turquoise subsurface on hill faces toward the sun, aerial perspective
   toward the horizon colour. NO dark smudge patches: make sure the reflection fallback and sky/cloud sampling never darken the
   far water, and the seabed caustic/hex net is masked out by water depth (no seabed light net where the sea is deeper than ~15 units
   or beyond 150 units from the coast).
4. Settings: water.wind (speed), water.winddir, water.swellsize, water.wild, water.farchop, water.farsun, water.farhaze,
   water.farfoam (F1 sliders). Keep GPU cost low (cascade sampling only); CPU FFT must stay under about 1.5 ms per frame total.
Do A first, then B. If short on time, finish A completely and leave B with a TODO-T21 note.
