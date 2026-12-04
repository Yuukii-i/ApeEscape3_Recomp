# Task T10: time of day core (hour setting, sun, sky tint, night lights, stylised night sky)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T10.md, task id T10.
1. New global settings `tod.on` (default 0), `tod.hour` (0..24 float), `tod.moonlight`. When on, an adjustment layer is
   applied on top of the zone's own settings each frame (never written back to the ini): sun direction/elevation from the hour
   (sunrise ~6, noon 12, sunset ~18, per-zone `tod.northyaw` rotation), sun colour warm at the horizon to white at noon,
   none at night (weak cool moon light instead), ambient/sky colour and tint blended between 4 keyframes (dawn, day, dusk,
   night) in a small table in code, fog colour tinted likewise, exposure/saturation slightly lower at night.
2. Lamps: `tod.lampnight` (0..1) scales lamp intensity up as it gets dark; lamps in *.lights.ini with a `night=1` flag are
   on only at night; unflagged lamps unchanged.
3. Sky: where sky pixels are drawn (depth == sky) blend toward our own stylised sky by darkness: soft gradient (dusk orange
   to deep blue), cartoon stars (hash grid, twinkle), a moon disc with soft glow opposite the sun. Day keeps the game sky.
   If a sky colour uniform already exists, use it for the blend.
4. F1 group "Time of day": enable, hour slider, preview speed test, northyaw; show hour:minute as text.
5. Do not change weather or cloud code; T9/T11/T12 build on this.
