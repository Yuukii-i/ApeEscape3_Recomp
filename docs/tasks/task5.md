# Task T5: geometry copy tool (clone level pieces)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T5.md, task id T5.
The scenery decoder (rd_scenery_decode.cpp/.h, rd_scenery.cpp) turns level geometry records into drawable pieces (name,
matrix, triangles; see RdScenery). Goal: let the user copy a piece (rock, tree, fence, house...) to a new place.
1. Data: `[clone]` entries in `<zone>.clones.ini` next to the lights ini (same loader style as rd_lamps.cpp): source name,
   absolute position or offset xyz, yaw, uniform scale, optional tint. Max 64.
2. Rendering: draw each clone through the same scenery draw path (and shadow casting + AO + the bounce probe grid input if
   the originals use them) using the source piece's vertex data with a new matrix. No new geometry decoding.
3. Editor in F1 "Clones": list pieces near the camera (like T4's picker if it exists, otherwise a simple list sorted by
   distance with a name filter). Buttons: add clone in front of the camera, select clone, move (X/Y/Z sliders and
   "drop to ground" using an existing ray/height query if any), yaw, scale, duplicate, delete, Save for zone.
4. If a source is not loaded in the current stage, the clone is skipped (log once).
