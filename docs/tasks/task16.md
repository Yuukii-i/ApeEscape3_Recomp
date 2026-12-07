# Task T16: fix link errors (declared but not defined functions)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T16.md, task id T16.
Everything compiles now; the link fails with 12 unresolved externals. Each is a function that is declared (header or extern) and
used, but has no matching definition at global scope (probably defined inside a namespace, inside an anonymous namespace, with a
different signature/constness, or never written). Find each definition (or write it, in the .cpp where its feature lives) so the
symbol exists with EXACTLY the declared signature at global scope:
- float ps2xTodCurrentHour(void); void ps2xTodSetCurrentHour(float); void ps2xTodOnStageChanged(const char*)   (T10/T11)
- int ps2xWeatherEffectiveType(bool); float ps2xWeatherEffectiveIntensity(bool); void ps2xWeatherOnStageChanged(const char*) (T12)
- struct RdGlossBrush ps2xGlossBrushGet(void); void ps2xGlossBrushSet(const RdGlossBrush&); void ps2xGlossFill(unsigned char);
  void ps2xGlossPresetWetShore(void); bool ps2xGlossUnsaved(void); bool ps2xGlossSave(void)                     (T14)
The callers are in ps2_debug_panel.cpp (unity build ps2EntryRunner) and rd_scenery.cpp. Check that the definition files are
actually part of the build (ps2xRuntime/CMakeLists.txt source list) and that definitions are not inside `#if` blocks that are off.
Then check the same mistake class for any other function the new T1-T14 code declares with `extern`/in headers. No new features.
