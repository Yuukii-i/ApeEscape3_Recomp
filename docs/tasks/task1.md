# Task T1: cone (spot), directional and rectangle lights for the lamp editor
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T1.md, task id T1.
Today a lamp is a point light (sphere, rd_lamps.h/.cpp, saved in *.lights.ini, shaded where the lamps are applied).
1. Add per lamp: `type` (0 point, 1 cone/spot, 2 directional patch light, 3 rectangle area), direction
   (yaw, pitch in degrees), cone angle (full angle) and edge softness, for type 3 a width/height. Keep radius as range.
2. Light maths in the existing lamp shading path: cone = smooth falloff between inner/outer angle times distance falloff;
   type 2 = parallel light inside a radius volume with soft edge; type 3 = a rectangle facing the direction with soft edges.
   If lamps are uploaded in a fixed uniform struct, extend it (watch std140 + static_assert) and keep kRdMaxLamps.
3. Editor (F1 lamp panel): type combo, yaw/pitch sliders, angle, softness, width/height; draw a wire gizmo for the shape and
   its direction next to the existing lamp gizmo. Save/load new keys in *.lights.ini (old lines without them = point light).
4. Optional: extend the existing light beam (FEAT-BEAM) so a cone lamp can show a visible beam along its direction.
