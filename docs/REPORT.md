Task W1b

## Summary of Changes

1. **Hide Game Water via Matrix Translation Y (`PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp`, `NOTES.md`, marked `// FEAT-WATER1b`)**
   - Replaced the `flag32` (`record+0x32`) write in `ps2xSceneryTick` with writing `-100000.0f` to the record's matrix translation Y (`record+0x84`), storing the original float once per record (or `curTy + 100000.0f` if already `< -50000.0f`).
   - Kept the record-name verification before every write/restore, and restored the original float when switched off, on stage change, when Enhanced is off, and at shutdown.
   - In `rd_scenery_decode.cpp`, for water records whose `W[3][1] < -50000.0f`, added `100000.0f` right after reading `W` (before transforming vertices, `anyInSphere`, and `matrixH`) so `water` keeps its real position and `layoutHash`, `matrixHash`, `pieces`, shadows, bounce, and grass do not change or re-trigger.
   - Updated the **Hide game water** row in `NOTES.md` `"26. Hack Ledger"`.

2. **World-Space Distance Depth Tolerance (`PS2Recomp/ps2xRuntime/shaders/water.frag`, `PS2Recomp/ps2xRuntime/shaders/water.vert`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`, marked `// FEAT-WATER1b`)**
   - Extended `WaterUniforms` (C++ + GLSL std140, with `static_assert`) with `worldFromNdc`, `camRowW`, and `target`.
   - Updated `water.frag` to convert `sceneDepth` and `inWorldPos` to camera distance (`camRowW`), treating sky as infinitely far and showing water only when `waterDist <= sceneDist + max(0.5, 0.0005 * sceneDist)` world units.

## Verification
- Verified `WaterUniforms` std140 layout across `rd_water_vk.inc`, `water.vert`, and `water.frag`, and verified `record+0x84` offset and `W[3][1]` restoration before `matrixH`. Build and game execution were not run per task constraints.

STATUS: DONE
