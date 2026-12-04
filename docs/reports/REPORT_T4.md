Task T4

## Files and changes
- [rd_lamps.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h): Added `RdAttachedLamp`, `RdNamedObject`, `attachedLamps` / `selectedAttached` in `RdLampSnapshot`, and `ps2xAttachedLamps*`, `ps2xSceneryNamedObjects`, `ps2xEnhSetCameraPos`, `ps2xEnhGetCameraPos` declarations.
- [rd_lamps.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp): Added `attach=<pattern>|...` save/load in `*.lights.ini` (including T1/T2 fields; old files load unchanged), `ps2xAttachedLampsAdd/Select/Update/Delete`, and camera position helpers.
- [rd_scenery.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp): Collected active named actor and scenery records (`flag32 == 1` and visible Y) per frame in `ps2xSceneryTick` and exposed them via `ps2xSceneryNamedObjects`.
- [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc): Resolved `attachedLamps` against active named objects each frame (transforming local offset & direction by the record matrix), sorted nearest-first when total exceeds `kRdMaxLamps`, and fed into T1/T2 shading and optional cone beams.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added `"Object picker"` checkbox in `group("Lamps")` showing objects within 400 units of the camera (click to create a warm radius-120 attached lamp), 2 s `[objpick] name dist` logging, and an editor for attached lamps.

## How to test in game
1. Open F1 -> Graphics -> Lamps and enable `Object picker`.
2. Verify objects within 400 units appear in the list and `[objpick] name dist` logs every 2 seconds.
3. Click an object name to attach a warm radius-120 lamp; adjust `Pattern`, `Offset`, `Color`, `Radius`, or T1/T2 options and verify it follows the object (and turns off if the object is hidden/removed).
4. Click `Save lamps` and reload the level to verify `attach=` lines in `*.lights.ini` persist.

## Settings names
- `*.lights.ini` line key: `attach=<pattern>|ox,oy,oz,r,g,b,intensity,radius,...` (no new `SETTING_FIELD` globals).

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
