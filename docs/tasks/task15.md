# Task T15: fix the compile errors of tasks T1-T14 (build log)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T15.md, task id T15.
The combined build failed. All errors are in docs/tasks/BUILD_ERRORS.txt (file(line): error). Fix every one at its root cause:
- ps2x_config.cpp ~line 511: a stray extra `}` after ps2xEnhanceSetDebugView.
- Missing includes: <fstream>, <array>, <unordered_set> (and anything else the errors imply) in the .inc/.cpp that use them
  (rd_enhance_vk.inc and rd_scenery_vk.inc are #included by rd_gfx_vk.cpp, so add includes at the top of rd_gfx_vk.cpp or in the
  .inc, outside the namespaces).
- rd_enhance_vk.inc: `waterCopyShoreGrid` not found (declare/define it before use, matching its anonymous-namespace
  declaration), an `else` without `if` near line 5192, undeclared `nLamps` / `resolvedLamps` near 5836, undeclared `linear`
  (sampler key / constant, around 6175-6238; the SamplerKey order is {minFilter, magFilter, wrapS, wrapT}), and
  `RdEnhanceSettings::Wind` has no member `dir` (use the correct member name or add it to Wind in rd_enhance.h as a
  SETTING_FIELD, consistently with weather/wind code).
- rd_scenery_vk.inc: RdCloneVkState lacks the member `loggedMissing` (add it) and the vector/array errors above.
Errors can hide others behind them: after fixing, re-read every block you touched for the same mistake class (missing
include, wrong member name, undeclared local, brace balance), and check all new code from T1-T14 for brace balance and
shader/struct (std140, static_assert) consistency. Do not add features. Do not change behaviour beyond the fixes.
