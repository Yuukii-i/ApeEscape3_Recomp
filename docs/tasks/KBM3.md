# Task KBM3 - raw mouse camera: set the view direction per game frame

Implement this now. Edit ONLY these 3 files, no headers:
PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp, PS2Recomp/ps2xRuntime/src/lib/dev/free_cam.cpp,
PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp.
Use ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit.
Mark every changed/added line with `// FEAT-KBM3`.

## Ground truth (PCSX2, docs/golden_pcsx2.md "Player camera smoothing")
- Player camera object (list entry 0, vtable 0x6B19A8, name string "player_camera" at obj+0x10): yaw +0x230 = target,
  +0x234 = current. The game's eye does NOT snap to the yaw: it glides there over many frames on a straight line.
  That glide is why the mouse feels like a "camera patch". KBM2 writes the yaw copies at VBlankStart (60/s, not per frame).
- Every game frame the main view goes through lookAt 0x406558 with ra 0x359F30 and a0 = 0x785B70. free_cam.cpp camHook
  already hooks exactly this call: a1 -> eye (3 floats), a2 -> fwd (3 floats, = target - eye, length = distance).
- Yaw convention: fwd = (h*sin(yaw), fwd.y, h*cos(yaw)), h = horizontal length of fwd.

## Changes
1. Pad.cpp: add `bool ps2xKbmViewOverride(uint8_t *rdram, float eye[3], float fwd[3])` (after ps2xKbmApplyCamera):
   a. Call `ps2xKbmApplyCamera(rdram)` first (mouse deltas are now applied once per game frame, here).
   b. Return false unless ALL hold: ps2xKbmCaptured(); env `PS2X_KBM_RAW` is not "0" (read once, default on);
      the camera list has exactly 1 entry ((end-begin)/4 == 1, so no camera blend/cutscene); entry 0 obj vtable == 0x6B19A8;
      the 13 bytes at obj+0x10 equal "player_camera"; yaw = float at obj+0x234 is finite and |yaw| <= 7;
      h = sqrt(fwd[0]^2 + fwd[2]^2) > 1e-3 and all eye/fwd values finite.
   c. target = eye + fwd. newFwd = (h*sin(yaw), fwd[1], h*cos(yaw)). eye = target - newFwd; fwd = newFwd. Return true.
   d. Log at most once per 2 s while overriding: `[kbm] raw yaw=%.3f gameYaw=%.3f h=%.1f` (gameYaw = atan2(old fwd x, old fwd z)).
2. free_cam.cpp camHook: declare `extern bool ps2xKbmViewOverride(uint8_t *, float *, float *);` at file scope.
   Inside the existing `ra == kCamCallerRa && a0 == main matrix` branch, in the `!s_fc.active` case (free camera off),
   AFTER remEye/remFwd are stored: if ps2xKbmViewOverride(rdram, eye, fwd) returns true, memcpy eye to rdram+a1 and
   fwd to rdram+a2 (12 bytes each). Free camera behaviour must not change when it is active.
3. EeScheduler.cpp: remove the `ps2xKbmApplyCamera(m_rdram)` call in the VBlankStart case (and its extern if unused).

## Acceptance (Claude checks)
- Only the 3 files changed; ApplyCamera is called only from ps2xKbmViewOverride; override skipped when list count != 1.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task KBM3`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM3 FINISHED ===` (or `=== TASK KBM3 BLOCKED ===`) on its own line.
