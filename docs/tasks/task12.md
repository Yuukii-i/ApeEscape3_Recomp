# Task T12: weather (rain, wind, cloudy, sunny) with per level allow list
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T12.md, task id T12. Uses T9 clouds / T10 time /
T6 ripples if they exist (check; otherwise skip those links and say so in the report).
1. Global settings: weather.mode (0 off, 1 fixed, 2 random on level entry), weather.type (0 sunny, 1 cloudy, 2 rain, 3 windy,
   4 storm), weather.intensity (0..1). Per zone ini: `weather.allow` (default 1; 0 for space/indoor levels = always sunny).
2. Rain: screen space falling streaks in one fullscreen pass (3 depth layers of hashed streaks, wind slanted, stronger near
   the camera), wet look (darker, more saturated ground, gloss boost from depth/normal reconstruction), ripple rings on water via
   the T6 ripple field if it exists, slight grey fog increase, sun shafts reduced.
3. Cloudy: darker flatter light (sun strength x0.5, grey sky tint), clouds.coverage up if T9 exists. Sunny = unchanged.
4. Windy: cartoon wind streaks (long thin curved white lines drifting across the screen, few and soft), faster grass sway
   (rd_grass.cpp has a wind strength to look at), slightly faster foam/waves.
5. Storm = rain + wind + occasional lightning flash (brief global brightness pulse every 8-20 s, optional lamp flash).
6. F1 group "Weather": mode, type, intensity, preview buttons. Weather is an adjustment layer, never saved into a zone ini.
