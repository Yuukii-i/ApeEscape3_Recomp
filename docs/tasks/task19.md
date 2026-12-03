# Task T19: real water physics around characters + a convincing far ocean
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T19.md, task id T19.
Files: rd_water_vk.inc, shaders/water_ripple.frag, shaders/water_surf.frag, rd_enhance.h/rd_enhance_profile.cpp, ps2_debug_panel.cpp (Water group).
Today (T6) a 512x512 ripple field bends the normal and adds foam: user says it is too weak, it must look like believable water physics.
## A. Interaction (near water)
1. Make the ripple field a real height-field simulation: 1024x1024 R16F (height) + velocity (RG16F ping-pong or two textures),
   window 256 units following the character, 2 sim sub-steps per frame with a fixed dt, wave speed + damping settings, reflecting
   boundary at the shore (use the coast distance map / water height map: no water = wall), absorbing at window edges.
2. DISPLACE the surface: use the field height in the ray/plane hit of water_surf.frag (refine 2 steps) so ripples have real
   silhouette, refraction offset from the field normal, and visible parallax on the seabed; keep it stable (clamp slope).
3. Sources: feet/body moving through water (swept line between last and current position, strength by speed and by wetness depth),
   jump/land impact = big radial impulse plus a splash crown ring, swimming = wake (two diverging fronts behind the character,
   Kelvin-like) via pushing along the velocity direction. Use the previous/current position already tracked in T6.
4. Foam: store a persistent foam/wetness texture (R8, 1024, same window, slow fade 3-5 s) written where the field is steep or on
   impacts; drawn as bubbly foam (noise + threshold) trailing behind.
5. Splash droplets: if there is no particle system, draw 64-128 small bright billboards (instanced quads in the water pass, CPU spawned
   on impacts, gravity, fade 0.6 s, white-blue, additive soft) at the feet on entry/exit and fast movement.
6. Settings (SETTING_FIELD + F1): water.react (strength), water.reactwave (wave speed), water.reactdamp, water.reactdisp (displacement
   scale), water.reactsize, water.reactfoam, water.splash (0..2).
## B. Far ocean (beyond ~150 units from the shore, to the horizon)
User feedback: far waves look cheap and amateur, like a regular wave pattern laid on top. Real open ocean has NO regular waves:
it is long, low, calm SWELL HILLS (rolling, random, all different sizes and spacing, drifting slowly and changing shape), with
only small soft bumps/chop on top of them. Real recognisable waves exist only near the shore (the existing shore/foam work).
Rebuild the far shading in water_surf.frag as a heightfield-shaped ocean, not as a wave texture:
1. Swell: height = sum of 6-8 long directional sine/Gerstner components with irrational wavelength ratios (100-600 units), random
   per-component direction spread (within ~60 degrees of the wind direction), random phases, speeds from the deep-water dispersion
   (v ~ sqrt(wavelength)), amplitudes with a decaying spectrum (long = biggest), plus a slow domain warp and amplitude modulation by
   low-frequency noise so crests are broken, uneven and never repeat. Keep slopes gentle (calm sea). Hills visibly roll toward the
   shore. Fade the swell in from the shore zone (nothing at the coast) and keep it stable.
2. Chop: small soft bumps on top (3-4 octaves of noise-advected normals, wavelength 3-30 units), amplitude shrinking with distance
   (pixel-footprint filtered) so the far sea shows mostly hills and the distant deep sea shows just fine bumpy texture, not stripes.
3. Shading by the hill/chop normal: fresnel with real sky reflection (screen sky where available, else gradient), sun glitter as a
   GGX/NDF lobe with roughness from the filtered slope (broad sparkling path toward the sun), slightly lighter turquoise on the
   sunward faces of hills (subsurface), darker in troughs, very sparse tiny foam flecks only on the steepest hill crests, aerial
   perspective toward the horizon sky colour (exponential) so the sea meets the sky softly.
4. Use the swell height in the ray hit too (2 refine steps) so hills silhouette against the horizon, with distance fade.
5. Keep the shore/near look from W4b/W4c unchanged inside ~150 units; cross-fade smoothly. Settings: water.wild (exists) scales
   swell height; add water.swellsize (wavelength scale), water.swellspeed, water.farsun (glitter), water.farchop, water.farhaze.
Order the work: A first, B second; if you run short, finish A fully and leave B partially with a TODO-T19 note.
