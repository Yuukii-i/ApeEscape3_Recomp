# Task T11: day cycle modes (cycle, random per level, one global clock)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T11.md, task id T11. Needs T10 (tod.hour); if it
does not exist, STOP and write STATUS: BLOCKED - T10 missing.
1. New setting `tod.mode` (Int, global config like the other global enhance options in ps2x_config, not per zone):
   0 fixed (use tod.hour), 1 cycle (hour advances in real time: `tod.cyclemin` real minutes per 24 h, default 24), 2 random on level
   entry (pick a new hour when a stage loads, `tod.randday` = fraction of daytime hours, default 0.6), 3 global clock (one clock
   that advances with total play time, minutes per day = tod.cyclemin, saved in the config so it continues next session).
   A zone ini may force `tod.allow=0` (indoors, space: always fixed day) and `tod.fixedhour`.
2. Find where stage changes are detected (the water hide logic in rd_scenery.cpp has a stage change hook) and use it for mode 2.
3. Hour changes on level entry do not blend; the cycle moves continuously.
4. F1: mode combo, minutes per day, random day weight, "set hour now" slider, text of the current hour. Persist the global clock.
