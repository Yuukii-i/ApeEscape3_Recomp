Task T59

## Summary of Changes
Fixed the inverted wet sand / rock classification by building a smooth Beach Mask (`0` = rock/wall, `1` = sand) in the obstacle field worker from terrain `rise/run` slope and connected-component flood fill, correcting `isRockObst`, adding user `"2 Sand (force beach)"` overrides, and adding the `"Beach mask"` show mode.

### Modified Files
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc` (`// FEAT-T59`)
   - Added `sandOverride` rasterization for `WaterObstacleShape::type == 2` ("Sand (force beach)") alongside `type == 0` ("Rock") and `type == 1` ("Calm").
   - Built `beachMaskA` on the `512x512` worker grid using 4-connected land component flood-fill (marking small isolated protruding blobs as rock), multi-source BFS from water into land to compute horizontal run distance and waterline height, coastal `rise/run < 0.35` classification, flood-fill propagation into rock/land interiors and shallow water, and user `rockMask` / `sandOverride` overrides.
   - Logged `[water] beach mask: sand cells=%u rock cells=%u`.
   - Replaced the buggy `steepObst = (shD > 2.0f) || (maxNbrD > 0.65f)` water-depth check with `(depth <= 0.08f) && (beachMaskA[aIdx] < 0.5f)` (respecting `sandOverride`) so beach cells are no longer misclassified as rock obstacles.
   - Upsampled `beachMaskA` to `1024x1024`, applied a 2-pass 3x3 box blur, and packed it into `uObstEnergy.a` (`dst[idx * 4u + 3u]`).
   - Updated `ps2xWaterDebugShowMode()` clamp to `0..12` and `WaterObstacleShape::type` clamp in save/load to `0..2` (preserving backwards compatibility with existing `.water.ini` files).

2. `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp` (`// FEAT-T59`)
   - Added `"Beach mask"` (index 12) to `"Water show"`.
   - Added `"2 Sand (force beach)"` to the Obstacles shape type combo, list labels, and polygon outline colours.

3. `PS2Recomp/ps2xRuntime/shaders/water_surf.frag` (`// FEAT-T59`)
   - Switched the `!isWater` wet sand & backwash residue weight to `scBeach * notVertical`, where `scBeach = texture(uObstEnergy, scArrUv).a` and `notVertical = smoothstep(0.20, 0.45, sceneNormalY)` only suppresses near-vertical faces.
   - Updated `onRockOrSteep` (`hitBeach < 0.5 || sceneNormalY < 0.35 || reflMap.g < 8.0`) so rocks meet water cleanly.
   - Added `showMode == 12` ("Beach mask": white sand, red rock) for both `!isWater` land/rock pixels and `isWater` pixels.

4. `PS2Recomp/ps2xRuntime/shaders/water_mesh.vert` (`// FEAT-T59`)
   - Switched `swashH` mask `sandOnly` to `textureLod(uObstEnergy, arrUv, 0.0).a` (`beachMask`).

5. `PS2Recomp/ps2xRuntime/shaders/water_foamsim.frag` (`// FEAT-T59`)
   - Multiplied the backwash foam source (`sandMask`) and `"Foam test"` shoreline band by `obst.a` (`beachMask`) so beach backwash foam only spawns on sand.

## Verification
- `glslangValidator.exe -V -l` on `water_mesh.vert` + `water_surf.frag`: passed (exit code 0).
- `glslangValidator.exe -V` on `water_foamsim.frag`: passed (exit code 0).
- `Select-String` confirmed `FEAT-T59` markers across all modified files.
- No game execution, CMake/Ninja build, or git commit was performed.

STATUS: DONE
