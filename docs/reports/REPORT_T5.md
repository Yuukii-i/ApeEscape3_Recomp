Task T5

## Files and changes
- [rd_lamps.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h): Added `kRdMaxClones = 64u`, `RdClone`, `clones`/`selectedClone`/`clonesUnsaved` in `RdLampSnapshot`, and `ps2xClones*`, `ps2xSceneryFindPieceIndex`, `ps2xSceneryGroundY` declarations.
- [rd_lamps.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp): Added `<zone>.clones.ini` (`[clone]` sections) loading/hot-reloading in `ps2xLampsTick`, and `ps2xClonesAdd/Select/Update/Duplicate/Delete/Save`.
- [rd_scenery.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp): Added `ps2xSceneryFindPieceIndex` (active piece name -> index map) and `ps2xSceneryGroundY` (downward raycast against `scn->pieces`).
- [clone.vert](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/clone.vert), [clone.frag](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/shaders/clone.frag), [CMakeLists.txt](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/CMakeLists.txt): Added textured + normal-shaded + tinted clone shaders and CMake `glslc` build/copy rules.
- [rd_scenery_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_vk.inc), [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc), [rd_gfx_vk.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp), [rd_bounce.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_bounce.cpp): Rendered clones into LOADed colour+depth before post-processing (receiving AO/shadows/fog/DoF), into near/far sun shadow maps, and into the bounce probe grid BVH; missing sources are skipped and logged once.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added F1 `"Clones"` group with name filter, distance-sorted nearby pieces, `Add in front of camera`, X/Y/Z, `Drop to ground`, `Yaw`, `Scale`, `Tint`, `Duplicate`, `Delete`, and `Save for zone`.

## How to test in game
1. Open F1 -> Graphics -> Clones, filter/select a nearby piece, and click `Add in front of camera`.
2. Adjust `X`/`Y`/`Z`, click `Drop to ground`, and tweak `Yaw`, `Scale`, and `Tint`; verify the clone renders with textures, casts sun shadows, and receives AO/fog.
3. Click `Duplicate`, `Delete`, and `Save for zone`, then reload the level to verify `<zone>.clones.ini` reloads.
4. Add a `[clone]` with a non-existent `source=` to `<zone>.clones.ini` and verify it is skipped with a single `[clone] missing source` log.

## Settings names
- `<zone>.clones.ini` (`[clone]`): `source`, `pos`, `yaw`, `scale`, `tint` (no new `SETTING_FIELD` globals).

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
