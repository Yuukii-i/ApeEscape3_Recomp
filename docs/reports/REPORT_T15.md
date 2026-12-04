Task T15

Summary:
Fixed every compile error reported in `docs/tasks/BUILD_ERRORS.txt` at its root cause and audited brace balance and `std140` / `static_assert` consistency across all T1-T14 modified files.

Fixes Applied:
- `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`:
  - Removed the stray extra closing brace `}` after `ps2xEnhanceSetDebugView` (line 511).
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`:
  - Added missing standard headers `<array>`, `<fstream>`, and `<unordered_set>` at the top of the file, resolving `std::array<float, 3>` and `std::unordered_set<std::string> loggedMissing` in `rd_scenery_vk.inc` as well as `std::ifstream` / `std::ofstream` in `rd_enhance_vk.inc`.
  - Forward-declared `bool waterCopyShoreGrid(float outBounds[4], uint32_t &outSize, std::vector<float> &outDist);` before `#include "rd_enhance_vk.inc"`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`:
  - Moved `waterCopyShoreGrid(...)` outside the anonymous namespace to match its file-scope forward declaration in `rd_gfx_vk.cpp`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`:
  - Moved the `else if (ps2xGlossBrushGet().active && hitValid)` branch out of the nested `if (erasing) ... else ...` block to pair with `else if (brushOn || grassBrushOn)`.
  - Lifted `struct ResolvedLamp`, `std::vector<ResolvedLamp> resolvedLamps`, and `uint32_t nLamps` out of the inner `{ // FEAT-LAMP FEAT-GLOW` block so they are in scope for the cone-lamp beam loop.
  - Defined `const VkSampler linear` via `getOrCreateSampler(SamplerKey{rdgfx::TextureFilter::Linear, rdgfx::TextureFilter::Linear, rdgfx::TextureWrap::Clamp, rdgfx::TextureWrap::Clamp})` before its uses in `enhApplyEffects`.
  - Replaced `settings.wind.dir` with `settings.wind.angle` (matching `RdEnhanceSettings::Wind` in `rd_enhance.h`).

Verification Audit:
- Checked brace balance (`{` == `}`, diff = 0) across all 13 modified C++ and GLSL files.
- Verified `0` remaining `wind.dir` references across `PS2Recomp/ps2xRuntime/src/`.
- Verified `fx_effects.frag` `Settings` block (`6` `mat4`s + `616` `vec4`s) matches `EnhFxUniforms` `static_assert(sizeof(EnhFxUniforms) == (6 * 16 + 616 * 4) * sizeof(float))`.

STATUS: DONE
