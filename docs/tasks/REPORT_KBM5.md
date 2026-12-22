Task KBM5

Implemented host-owned raw mouse camera state in `PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp` (marked `// FEAT-KBM5`):
- Added `kbmRawMode()` (`PS2X_KBM_RAW` default on, `PS2X_KBM_RAW=0` keeps the old `ps2xKbmApplyCamera` path and returns `false` from `ps2xKbmViewOverride`).
- Added `g_kbmResetCamState` (set on capture off) and host-owned `s_yaw`, `s_pitch`, `s_dist`, `s_wallDist`, `s_camObj`, `s_lastTimeNs` inside `ps2xKbmViewOverride`, initialized from the matched `player_camera` (`+0x230`, `+0x24C`, 3D `|target - eye|`) on capture start or object change, and updated thereafter only by mouse deltas (`g_kbmAccDx`/`g_kbmAccDy`) with existing sensitivity, signs, and pitch clamp.
- On every matched `lookAt` call while captured, writes `s_yaw` to `+0x230..+0x238` and `s_pitch` to `+0x24C..+0x254`.
- Computes `desired` from `obj+0x280` when finite and in `[20, 200]` (else `55`), updates `s_wallDist = min(desired, gameDist)` when the horizontal angle between game forward and `s_yaw` is `< 12` degrees, drops `s_dist` immediately to `s_wallDist` or grows toward `min(desired, s_wallDist)` at up to `150` units/s using `steady_clock` `dt` clamped to `0.05` s.
- Rebuilds `fwd` and `eye` using game elevation `atan2(fwd[1], h)`, `s_yaw`, and `s_dist`, preserving `target`, and logs `[kbm5] yaw= pitch= dist= desired= gameDist= ang= rest@280=` every 2 s.
- Kept KBM4 `player_camera` matching (vtable `0x006B19A8`, name `"player_camera"`, eye/target within `2.0`), returning `false` when unmatched.
- Not built or run (file read/edit only, per task constraints).

STATUS: DONE
