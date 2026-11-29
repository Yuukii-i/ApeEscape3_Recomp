Task LA1

## Files Touched (`// FEAT-LIGHT1`)
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`
   - Added `RdEnhanceSettings::Light` (`on=false`, `strength=0.0f`, `sun={1.12f, 1.05f, 0.92f}`, `shade={0.86f, 0.92f, 1.06f}`).
   - Declared `bool ps2xRdSunLastDir(float outDir[3], float outCam[3] = nullptr);`.
2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`
   - Added `light.on`, `light.strength`, `light.sun`, `light.shade` to `kSettingFields`.
3. `enhanced/levels/default.ini`
   - Added `light.on=1`, `light.strength=0.7`, `light.sun=1.12,1.05,0.92`, `light.shade=0.86,0.92,1.06`.
4. `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`
   - Appended `vec4 uLightSun;` and `vec4 uLightShade;` to the end of `Settings` (`std140`).
   - In `main()`: captured `vShadow = min(sceneryShadow(s, n), charShadow(s, n))` and `nSurf = n` (computed whenever `uShadow.x > 0.0` even if `uAo.x == 0.0`). When `!s.sky && uLightSun.w > 0.0 && uShadow.x > 0.0 && uScenery.x > 0.5 && uSunDir.w > 0.5`, computes `lit = clamp((vShadow - (1.0 - uShadow.x)) / uShadow.x, 0.0, 1.0) * smoothstep(0.0, 0.35, dot(nSurf, uSunDir.xyz))` and applies `color *= mix(vec3(1.0), mix(uLightShade.rgb, uLightSun.rgb, lit), uLightSun.w)` after `color *= shade` and before fog. Debug view 6 is unchanged.
5. `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`
   - Appended `float lightSun[4];` and `float lightShade[4];` to `EnhFxUniforms` (updated `static_assert` to `(6 * 16 + 22 * 4) * sizeof(float)`), filled in `enhFillFxUniforms` (`lightSun[3] = s.light.on ? s.light.strength : 0.0f`).
   - Cached `worldFromNdc` and `camPos` in `enhanceApply`, and in `sunSampleRect` unprojected `(0.5*(x0+x1), 0.5*(y0+y1))` (unclamped) at depths `0.2` and `0.8`, storing normalized `far - near` and `camPos` thread-safely under `s_sunDirMutex` (`sunGetLastDir`).
6. `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`
   - Included `<mutex>` and implemented `ps2xRdSunLastDir(float outDir[3], float outCam[3])` forwarding to `rdgfx_vk::sunGetLastDir`.
7. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
   - Added non-Vulkan stub for `ps2xRdSunLastDir` and extended the once-per-second `[sun]` log with `dir=%.3f,%.3f,%.3f cam=%.1f,%.1f,%.1f` (or `dir=none cam=none`).
8. `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`
   - Added `"Sunlight"` group (`On`, `Strength` 0..1, `Sun` and `Shade` `SliderFloat3` 0.5..1.5, saved via existing level/zone save).
   - Extended `"Sun"` group with the last game-sun direction (or `"not seen yet"`) and `"Point shadows at the game's sun"` button that copies it into `s.sunDir` and marks `changed = true`.

## NDC Convention Used
- Used the exact Vulkan NDC convention of `surfaceAt(vec2 p)` in `shaders/fx_effects.frag:77-78`:
  - `px, py` in render-target pixels (origin top-left, `+Y` down, matching `sunSampleRect` and `gl_FragCoord.xy`) without clamping.
  - `ndc = ((px - vpX0) / vpW0 * 2 - 1, (py - vpY0) / vpH0 * 2 - 1)` where `(vpX0, vpY0, vpW0, vpH0)` is `s_vk.enh3dViewport` (falling back to `(vpX, vpTopY, vpW, vpH)`), so `ndc.x` is `[-1, +1]` left-to-right and `ndc.y` is `[-1, +1]` top-to-bottom.
  - Unprojected two depths `dNear = 0.2` and `dFar = 0.8` (Vulkan `[0, 1]` depth where `0` is near and `1` is far/sky, matching `kSkyDepth = 0.9999999`) with `worldFromNdc` (`inv[4][4]` from `enhBuildMatrices`), then normalized `pFar - pNear` so the direction points away from the camera in world space (`+Y` up).

## Verification
- Re-read edited regions in `rd_enhance.h`, `rd_enhance_vk.inc`, `rd_gfx_vk.cpp`, `shaders/fx_effects.frag`, `rd_view.cpp`, and `ps2_debug_panel.cpp`; verified `<mutex>` include, `EnhFxUniforms`/`Settings` std140 layout match, declaration-before-use, and scope.

STATUS: DONE
