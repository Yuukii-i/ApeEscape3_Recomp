# Task T3: selective glow (bloom) and character edge light
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T3.md, task id T3.
Existing bloom: shaders/fx_bloom.frag + the bloom pass in rd_enhance_vk.inc (settings struct in rd_enhance.h).
1. Make bloom selective: new settings glow.on, glow.threshold, glow.knee, glow.strength, glow.tint (Float3), glow.softness.
   Only pixels above the threshold (soft knee) feed a wide, multi-scale, energy-conserving blur (dual Kawase or 5 mip
   downsample/upsample chain, reuse the existing chain if there is one); add it to the scene before tone mapping in
   fx_composite/fx_effects. Keep the old bloom unchanged when glow.on = 0.
2. Character edge light (rim): new settings rim.on, rim.strength, rim.width, rim.color (Float3), rim.sky (use sky colour).
   Use the existing character mask/ID buffer if the DoF/shadow passes have one (look in rd_enhance_vk.inc for the
   "characters" debug view 6); light the silhouette edge toward the side the sun/dominant light comes from (use the sun
   direction already uploaded to fx_effects), fade by distance. If no character mask exists, derive it like debug view 6 does.
3. F1 groups "Glow" and "Rim light"; debug views stay as they are. Defaults off.
