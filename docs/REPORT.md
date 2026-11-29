Task LA5

## Files Touched (`// FIX-SHAFT2`)
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`
   - Added `shafts.nearCut = 0.0f`, `rays.side = 0.0f`, and `rays.contrast = 1.0f`.
2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`
   - Added `SETTING_FIELD` entries for `shafts.near`, `rays.side`, and `rays.contrast`.
3. `enhanced/levels/default.ini`
   - Added `shafts.near=700`, `rays.side=0.2`, `rays.contrast=2`.
4. `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`
   - Added `"Near cut"` (`0..3000`) to `"Light shafts"`, and `"Side"` (`0..1`) / `"Contrast"` (`1..6`) to `"Light rays"`.
5. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`
   - Confirmed `u.raysParam[3]` was unused; passed `s.shafts.nearCut` in `u.raysParam[3]`.
   - Appended `float raysExtra[4];` at the end of `EnhFxUniforms` (updated `static_assert` to `(6 * 16 + 27 * 4) * sizeof(float)`), passing `s.rays.side` in `u.raysExtra[0]` and `s.rays.contrast` in `u.raysExtra[1]`.
6. `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`
   - Appended `vec4 uRaysExtra;` at the end of `Settings` (`std140`).
   - **Part A (`lightShafts()`)**: Per step in `inRect(q)`, computes `far` as the minimum of `(b.sky || nearCut <= 0.0) ? 1.0 : smoothstep(nearCut * 0.75, nearCut * 1.25, b.dist)` across `q`, `q - vec2(2.0, 0.0)`, and `q + vec2(2.0, 0.0)` (outside `inRect` counts as `1.0`), restores `bright` from `uLevel1` (`luminance > 0.6`), adds tight sky-core `disc = (b.sky || b.dist > 20000.0) ? exp(-d*d/(0.12*0.12)) : 0.0`, and accumulates `(bright + vec3(disc)) * far * weight`.
   - **Part B (light rays in `main()`)**: Computes `litRay = pow(litSum / 32.0, max(uRaysExtra.y, 1.0))` and `phase = side + (1.0 - side) * pow(max(dot(viewDir, uSunDir.xyz), 0.0), max(uRaysParam.y, 1.0))`, keeping `uRaysParam.z` (`rays.sky`) on `s.sky` pixels.

## Verification
- Re-read `shaders/fx_effects.frag` and `rd_enhance_vk.inc`; verified `EnhFxUniforms`/`Settings` `std140` layout match (204 floats), variable names, and declaration order.

STATUS: DONE
