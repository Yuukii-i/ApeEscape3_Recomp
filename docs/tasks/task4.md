# Task T4: lights attached to game objects (alarms etc.) and an object picker
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T4.md, task id T4.
Goal: lamps that follow named game objects, so for example the monkey alarm lights really light the environment.
1. In rd_lamps.cpp add an "object light" kind: key `attach=<name pattern>` plus local offset, colour, intensity, radius and
   the T1/T2 fields if present. Each frame find matching scenery/object records (decoder in rd_scenery_decode.cpp and
   rd_scenery.cpp know record names + matrices; for dynamic objects use whatever per-frame object/matrix list already exists,
   search for how characters or enemies are tracked, e.g. the DoF character focus) and place the lamp at record position +
   offset, rotated by its matrix. Max lamps stays kRdMaxLamps (nearest first).
2. Picker: F1 checkbox "Object picker". Show a list of object/record names within 400 units of the camera (name, distance),
   click one to create an attached lamp for it (default warm light radius 120). Also log the names once every 2 s when the
   picker is on: `[objpick] name dist`.
3. Save/load in *.lights.ini (new line type, old files unchanged). If an attached object is hidden or missing, the lamp is off.
