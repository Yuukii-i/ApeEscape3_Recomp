Task T12

Summary:
Implemented the global Weather system (sunny, cloudy, rain, windy, storm) as a non-destructive adjustment layer with per-zone `weather.allow`, screen-space rain/wet/wind/lightning effects, T9 cloud coverage link, T10 time-of-day compatibility, T6 water rain ripples, and grass/wave wind boosts.

Integration Check:
- T9 clouds: present (`clouds.coverage` boosted on cloudy/rain/storm).
- T10 time of day: present (`enhApplyWeatherLayer` composes cleanly after `enhApplyTodLayer`).
- T6 ripples: present (`water_ripple.frag` & `rd_water_vk.inc` receive raindrop impulses and wave/rhythm boost).

Changes:
- Global Settings & Per-Zone Allow:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: Added `RdEnhanceSettings::Weather { bool allow = true; }` and global weather API declarations (`ps2xWeatherMode`, `ps2xWeatherSetMode`, `ps2xWeatherType`, `ps2xWeatherSetType`, `ps2xWeatherIntensity`, `ps2xWeatherSetIntensity`, `ps2xWeatherSaveConfig`, `ps2xWeatherOnStageChanged`, `ps2xWeatherEffectiveType`, `ps2xWeatherEffectiveIntensity`).
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: Registered `weather.allow` (only per-zone field; weather mode/type/intensity are global).
  - `PS2Recomp/ps2xRuntime/src/lib/config/ps2x_config.cpp`: Added `weather_mode`, `weather_type`, `weather_intensity` load/save in `ps2x.ini`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp`: Hooked `ps2xWeatherOnStageChanged(stage.c_str())` on stage transitions for mode 2 (random on level entry).
- Adjustment Layer & Lightning:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Added `enhApplyWeatherLayer` (cloudy sun darkening/grey tint/T9 cloud coverage boost, rain fog/shaft reduction, windy grass speed/strength boost, storm lightning pulse every 8-20s with optional lamp flash), `enhAnyEffect` check, and `weather0`/`weather1` in `EnhFxUniforms`.
- Screen-Space Rain, Wet Look, Wind Streaks, Lightning:
  - `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: Added `uWeather0` and `uWeather1` to `Settings`; implemented upward-surface wet darkening/saturation/gloss boost, 3 depth-layered hashed wind-slanted rain streaks, 2 layers of curved cartoon wind streaks, and storm lightning flash.
- Water Rain Ripples & Wave Boost:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc` & `PS2Recomp/ps2xRuntime/shaders/water_ripple.frag`: Extended `WaterRipplePush` to 80 bytes with `uRain` (`rainAmt`, `timeSec`) to inject raindrop ripple impulses into the T6 ripple field and boosted wave/rhythm speed during wind/storm.
- F1 Debug Panel:
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added `"Weather"` group (mode, type, intensity, active status, 5 preview buttons, and zone `weather.allow` checkbox).

STATUS: DONE
