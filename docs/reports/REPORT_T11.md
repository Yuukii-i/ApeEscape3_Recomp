Task T11

Summary:
Implemented day cycle modes (fixed, real-time cycle, random on level entry, and persisted global clock) with per-zone `tod.allow` / `tod.fixedhour` overrides and F1 UI controls.

Changes:
- Global Config (`ps2x_config.cpp` & `rd_enhance.h`):
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: Added `tod.allow` and `tod.fixedhour` to `RdEnhanceSettings::Tod`, plus global ToD config/clock declarations (`ps2xTodMode`, `ps2xTodSetMode`, `ps2xTodCycleMin`, `ps2xTodSetCycleMin`, `ps2xTodRandDay`, `ps2xTodSetRandDay`, `ps2xTodClockHour`, `ps2xTodSetClockHour`, `ps2xTodSaveConfig`, `ps2xTodOnStageChanged`, `ps2xTodCurrentHour`, `ps2xTodSetCurrentHour`).
  - `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`: Added `tod_mode`, `tod_cyclemin`, `tod_randday`, and `tod_clockhour` loading, saving (via `writeGraphicsKeysToIni` shared with `ps2xGfxSaveIni`), and atomic accessors.
- Per-Zone Overrides (`rd_enhance_profile.cpp`):
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: Registered `tod.allow` and `tod.fixedhour` in `kFields`.
- Stage Change Hook & Cycle Clock (`rd_scenery.cpp` & `rd_enhance_vk.inc`):
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp`: Invoked `ps2xTodOnStageChanged(stage.c_str())` on stage transitions.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Implemented modes 0 (fixed), 1 (continuous cycle at `tod.cyclemin` min/24h), 2 (instant random pick on stage entry weighted by `tod.randday`), and 3 (continuous global clock persisted to `ps2x.ini`), plus `tod.allow=0` override to `tod.fixedhour`.
- F1 Debug Panel (`ps2_debug_panel.cpp`):
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added mode combo, current hour text, `"Set hour now"` slider, minutes per day, random day weight, and zone `tod.allow` / `tod.fixedhour` controls.

STATUS: DONE
