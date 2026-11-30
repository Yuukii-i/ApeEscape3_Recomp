Task SUN1

Implemented seeing our sun, aiming it, guarding the game-sun button, and optional visible sky sun/moon (`// FEAT-OURSUN`):
- Editor "Show our sun" (`O` key while free camera is on + `"Show our sun (O)"` checkbox, turns off with free camera, never saved): projects `uSunDir.xyz` (`w = 0`) with `uClipFromWorld`; draws a 14 px yellow ring + centre dot with dark rim when on-screen, or an edge arrow pointing toward it when off-screen or behind (`clip.w <= 0`), plus `"Our sun: height N deg, compass N deg"` in the F1 `"Sun"` group and bottom-left hint box.
- Aiming in F1 `"Sun"` (`ps2_debug_panel.cpp`): added `"Height"` (-10..90 deg) and `"Compass"` (0..360 deg) sliders synced with `s.sunDir` (keeping `"Direction"` XYZ), and `"Set sun from camera view"` button (normalised free-camera forward).
- Game-sun guard: displays the game sun's height and disables/blocks copying when `y <= 0.05` (`"The level's sun is below the horizon, not used."`).
- Visible sky sun / moon (`skysun.on=0`, `skysun.size=1.5`, `skysun.color=1,0.95,0.8`, `skysun.glow=0.5`): appended `skySun` and `skySunExtra` (`EnhFxUniforms` `static_assert` updated to `(6 * 16 + 489 * 4) * sizeof(float)`), enabled `enhAnyEffect()` when `s.skySun.on` is true, and rendered disc + glow on sky pixels (`s.sky || s.dist > 20000.0`) after rays/shafts and before bloom without `worldFactor`.

Files touched:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`
- `enhanced/levels/default.ini`
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`
- `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`

Verification:
- Re-read all edited regions across all modified files to verify declaration-before-use, variable scope, and `std140` / `static_assert` alignment (no build or runtime execution was run).

STATUS: DONE
