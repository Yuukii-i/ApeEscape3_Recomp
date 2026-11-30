Task GL2b

## Summary
Replaced `speed * time` drift in grass wind and fog drift with CPU-accumulated drift offsets (`offset += dir * speed * dt`, `dt` capped at `0.1` s) so changing wind/fog speed or angle smoothly changes motion without jumping the noise pattern (`// FIX-WINDPHASE`).

## Where Offsets Are Integrated & Wrap Period
- **Grass wind** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc` inside `enhDrawGrass`):
  - `s_windOffX`, `s_windOffZ` integrate `cos(wAng) * settings.wind.speed * grassDt` and `sin(wAng) * settings.wind.speed * grassDt` (`grassDt` clamped to `[0.0, 0.1]` s).
  - Wrapped modulo `kGrassWrap = 614400.0` (`1024 * 600.0` world units, a large multiple of the 600-unit noise scale).
  - Passed in `GrassUniforms::extra[1..2]` (`uGrass.extra.yz`); `shaders/grass.vert` samples `wSample = (inPosH.xz - uGrass.extra.yz) / 600.0;` (which drives both wind bend and `outGust` shine bands in `shaders/grass.frag`). Flutter still uses `uGrass.camPos.w` (`time`).
- **Fog drift** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc` inside `enhApplyEffects`):
  - `s_mistOffX`, `s_mistOffZ` integrate `cos(ang) * settings.mist.speed * mistDt` and `sin(ang) * settings.mist.speed * mistDt` (`mistDt` clamped to `[0.0, 0.1]` s).
  - Wrapped modulo `kMistWrap = 614400.0`.
  - Passed directly in `u.mistDrift[0]` and `u.mistDrift[2]`; `shaders/fx_effects.frag` uses `vec3 driftOff = uMistDrift.xyz;` without multiplying by `uMistInfo.y` (`time`). Churn (`slowOff`) and `breath` keep using `uMistInfo.y`.

## Files Touched
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Accumulated and wrapped `s_windOffX/Z` in `enhDrawGrass` (passed via `gu.extra[1..2]`) and `s_mistOffX/Z` in `enhApplyEffects` (passed via `u.mistDrift[0..2]`).
- `PS2Recomp/ps2xRuntime/shaders/grass.vert`: Documented `uGrass.extra.yz` and sampled `(inPosH.xz - uGrass.extra.yz) / 600.0`.
- `PS2Recomp/ps2xRuntime/shaders/grass.frag`: Updated `uGrass.extra` uniform block comment to match `grass.vert`.
- `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: Changed `driftOff` to `uMistDrift.xyz` directly.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Changed `Wind` -> `Speed` slider to `0..800` with `ImGuiSliderFlags_Logarithmic`.
- `docs/REPORT.md`: This report.

## Verification
Static inspection of `std140` layouts (`GrassUniforms` and `EnhFxUniforms`), `dt` clamping (`0.1` s), wrap modulo arithmetic, and shader uniform matching completed. Build and runtime were not executed per task instructions.

STATUS: DONE
