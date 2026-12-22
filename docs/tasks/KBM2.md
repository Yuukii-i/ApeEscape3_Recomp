# Task KBM2 - mouse camera: always the active camera, no copy-agreement check

Implement this now. Edit ONLY PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp. No header changes.
Use ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit.
Mark every changed/added line with `// FEAT-KBM2`.

## Ground truth (user test + PCSX2)
- The camera list (begin ptr at 0x647A78, end ptr at 0x647A7C) holds camera objects; entry 0 is the camera the player sees.
- The KBM1 log showed the mouse writing alternately to 0x8F0DA0 (entry 0) and 0x8F44A0: when entry 0 failed the
  "copies within 0.5 rad" check (fast mouse moves, or yaw copies on both sides of +-pi), the loop fell to entry 1.
  Result: fast moves ignored, camera "resists". Left/right was inverted. Pitch range in the real game is
  [-0.960 (camera all the way up), +1.2217 (all the way down)].

## Changes in Pad.cpp
1. KbmConfig defaults (lines ~15-18): `yawSign = -1.0f`, `pitchMax = 1.2217f` (pitchMin stays -0.96f). Env overrides stay.
2. ps2xKbmApplyCamera, the loop at lines ~176-210: replace the "first valid entry" search with entry 0 only:
   - read the pointer at listPhys + 0; if 0 or objPhys > PS2_RAM_SIZE - 0x258u: return (mouse delta is dropped, fine).
   - read y[3] (obj+0x230) and p[3] (obj+0x24C).
   - REMOVE the pairwise check `fabs(y[a]-y[b]) > 0.5f`.
   - per copy j: only update that copy if it is finite and |y[j]| <= 7.0f (yaw) / finite and |p[j]| <= 1.6f (pitch);
     leave a bad copy untouched. If all three yaw copies AND all three pitch copies are bad, return.
   - keep the existing yaw wrap to [-pi, pi) and pitch clamp to [pitchMin, pitchMax] per copy, then write the copies back.
   No fallback to any other list entry.
3. Logging: keep the per-new-object `[kbm] cam obj=...` line. Add a rate-limited line, at most once per 2 s while mouse
   deltas arrive: `[kbm] y=%.3f,%.3f,%.3f p=%.3f,%.3f,%.3f dyaw=%.4f` (values after the write). Use kbmNowNs() for timing.

## Acceptance (Claude checks)
- Only Pad.cpp changed; no loop over list entries remains for picking the camera; no 0.5f pairwise check; defaults as above.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task KBM2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM2 FINISHED ===` (or `=== TASK KBM2 BLOCKED ===`) on its own line.
