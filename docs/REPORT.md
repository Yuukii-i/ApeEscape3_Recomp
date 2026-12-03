Task T67

## Verified Root Causes
1. **Purely negative splash impulse & round Gaussian dent** (`PS2Recomp/ps2xRuntime/shaders/water_ripple.frag:183-190`): `spMask` was a single centered Gaussian `exp(-(d*d)/(rSp*rSp))` with `v -= spMask * 26.0 * imp` and negatively biased `h += spMask * (nSp2 - 0.55) * 0.85 * imp`, carving a deep circular pit.
2. **Multi-frame splash re-injection** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc:4949-4965`): `cur.vy` is exponentially smoothed (`velAlpha = 1 - exp(-rDt * 14)`), so `landedInWater` (`pa.vy < -28.0f && (cur.vy - pa.vy) > 30.0f`) and `entered`/`exited` could re-trigger across multiple consecutive frames for a single jump/landing.
3. **Unbalanced running wake & accumulation** (`PS2Recomp/ps2xRuntime/shaders/water_ripple.frag:100,148-155`): `backD2` had a larger footprint than `frontD2` with nearly 1:1 velocity (`11.5` vs `-10.5`) and direct `h` push (`0.14` vs `-0.12`), while `h` clamped at `[-2.0, 2.0]` without restoring force or extra negative damping.
4. **No depth limit on mesh displacement** (`PS2Recomp/ps2xRuntime/shaders/water_mesh.vert:356-358`): `ripH = sampleRippleHeightLod(xz) * reactdisp * 1.35 * meshFadeRip` was added directly to `worldPos.y` with no limit against local still-water depth (`depth`), pushing the surface below the seabed in shallow water.
5. **Shading depth/transparency saw dipped water as gone** (`PS2Recomp/ps2xRuntime/shaders/water_surf.frag:691-694,1005-1006,1027`): `waterDepth` was computed from displaced `waterY` (`hitPos.y`), so downward ripple displacement triggered `waterDepth <= 0.001 -> discard` and `edgeAlpha = smoothstep(0.0, 0.4, waterDepth)` transparency.

## Changes & New Numeric Limits (`// FEAT-T67`)
- **`PS2Recomp/ps2xRuntime/shaders/water_mesh.vert`**:
  - Hard depth limit with `tanh` soft knee (no flat-bottomed disc): downward `ripH` capped at `min(0.35, 0.25 * depth)`; upward `ripH` soft-capped at `0.9` units (`0.9 * tanh(ripH / 0.9)`). Applied to `ripH` for all clipmap levels; passed to fragment shader via `outRipH` (`location = 2`).
- **`PS2Recomp/ps2xRuntime/shaders/water_surf.frag`**:
  - `waterDepth` uses `shadeWaterY = waterY - min(inRipH, 0.0)` so downward ripple displacement never causes `discard` or transparent `edgeAlpha`.
  - Ripple normal gradient uses `max(uWaterParam5.x, 0.25)` so normals still react when `reactdisp = 0` while geometry stays flat.
- **`PS2Recomp/ps2xRuntime/shaders/water_ripple.frag`**:
  - Splash source replaced with 6 randomly offset, randomly sized zero-mean droplet lobes (`0.3673 * gOut - gIn`) modulated by noise (`0.45 + 1.10 * nSp2`), `v` gain `9.5 * imp`, `h` kick `0.16 * imp`.
  - Moving wake made zero-mean with ~1:2 rear hollow vs front push (`frontMask * 5.2 - backMask * 2.6` in `v`, `0.035 / 0.0175` in `h`, wider rear footprint `0.95 * 0.75` vs `0.55 * 0.65`); idle standing-still pulse unchanged.
  - Added restoring force (`-10.0 * h` for `h < 0`, `-3.0 * h` for `h >= 0`), extra negative damping (`0.94` ramp for `h < -0.15` to `-0.75`), and tighter `h` clamp `[-0.85, 1.25]`.
- **`PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`**:
  - Added `TrackedRippleActor::splashCooldown` (`0.25f` s) so each entry/exit/landing event injects a splash burst at most once.

STATUS: DONE
