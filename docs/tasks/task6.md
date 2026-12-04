# Task T6: water reacts to characters (rings, wake, splashes)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T6.md, task id T6.
Water: rd_water_vk.inc + shaders/water_surf.frag (our own sea, wave gradient texture, foam, per place surface height map).
Read the W4b/W4c parts first.
1. Get the character world position (and previous frame position for speed); find how the DoF "character" focus mode gets it.
   Only act when the character is within 6 units of the water surface height at that x,z (water height map / level).
2. Add a ripple height field: 512x512 R16F (or R32F) ping-pong texture covering a 512 unit window that follows the
   character (snap to texel). Each frame: inject a disturbance at the feet (strength from speed), run a damped wave equation
   step (fullscreen fragment pass, no compute), and sample it in water_surf.frag to bend the normal and add foam on steep
   ripples. Also spawn expanding ring ripples when speed changes sharply (landing/jump) and a foam trail behind motion.
3. Optional: small bright splash droplets if a particle path already exists; skip if none.
4. Settings water.react (0..1, default 0.6), water.reactsize, water.reactfoam; F1 sliders. Fully off when water.on=0.
