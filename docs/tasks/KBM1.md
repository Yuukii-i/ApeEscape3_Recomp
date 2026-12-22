# Task KBM1 - native mouse camera + mouse gadget buttons

Implement this now. FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY these 3 files:
- `PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp`

NO header changes: declare shared functions with `extern` in the .cpp that calls them. DO NOT build, DO NOT run the game, no git. Mark every changed line `// FEAT-KBM1`.

## Ground truth (PCSX2, docs/golden_pcsx2.md "Camera controller")
- Camera list: u32 begin at guest 0x647A78, u32 end at 0x647A7C. Each 4-byte entry is a pointer to a camera object.
- In the active gameplay camera (the first entry in a level), yaw is a float in 3 copies at obj+0x230/+0x234/+0x238 (radians, wraps around +-pi). Pitch is a float in 3 copies at obj+0x24C/+0x250/+0x254 (seen from -0.786 to -0.960).
- Writing all 3 yaw copies while the game runs turns the camera around the player, and the game keeps the value. Guest RAM is `rdram + (addr & 0x1FFFFFF)`.
- Measured right-stick spin from the user's recordings: full deflection, clockwise, median 4 turns/s.

## Shared state (Pad.cpp, file scope, all atomics)
- Captured flag; accumulated mouse dx/dy (pixels, float stored in atomic as int64 times 1000); left-click time; right button held.
- Functions:
  - `ps2xKbmSetCaptured(bool)` / `ps2xKbmCaptured()`
  - `ps2xKbmAddMouse(float dx, float dy)`
  - `ps2xKbmLeftClick()`
  - `ps2xKbmSetRight(bool)`
  - `ps2xKbmApplyCamera(uint8_t* rdram)`
- Env (read once): `PS2X_KBM` (default 1; 0 disables everything), `PS2X_KBM_SENS` (rad per pixel, default 0.0025), `PS2X_KBM_YAW_SIGN` (default 1), `PS2X_KBM_PITCH_SIGN` (default 1), `PS2X_KBM_PITCH_MIN` (default -0.96), `PS2X_KBM_PITCH_MAX` (default -0.20), `PS2X_KBM_SPIN_RPS` (default 4), `PS2X_KBM_PULSE_MS` (default 120).

## A. SDL (ps2_sdl_platform.cpp)
1. Mouse buttons (case at line 2035):
   - A left click while free cam is NOT active, ImGui does not want the mouse, and KBM is not captured: set captured=true. This click is NOT a gadget use.
   - A left click while captured: `ps2xKbmLeftClick()`.
   - The right button while captured: `ps2xKbmSetRight(down)`.
   - Keep all existing free cam / lamp behaviour as it is when free cam is active.
2. Mouse motion (line 2056): when captured and free cam not active, `ps2xKbmAddMouse(ev.motion.xrel, ev.motion.yrel)`.
3. Key down Escape (no repeat) or window focus lost: release capture (captured=false, right=false).
4. Relative mouse mode (line 2238): `wantRel = (freecam wants it || ps2xKbmCaptured()) && !ImGui wants mouse`.

## B. Pad (Pad.cpp)
At both input sites, right after the state is built and before replay/injection: after line 618 (`applyKeyboardState(state, portState.analogMode);` block end, before `if (isPadPathRead()...` at 620) and after line 1206 (before the `PS2X_INJECT_PAD` block). Only for port 0, and only when captured:
- If less than PULSE_MS has passed since the last left click: rx=0x80, ry=0x00 (right stick fully up = the camera's facing direction).
- Else, if right is held: angle = -2*pi*SPIN_RPS*seconds_since_right_pressed (time-based, clockwise); rx = 128 + 127*cos(angle), ry = 128 - 127*sin(angle), clamped 0..255.

## C. Camera (EeScheduler.cpp)
In `processEvent`, VBlankStart case (line ~2970, EE thread), call `ps2xKbmApplyCamera(m_rdram)`. That function:
1. Returns if not captured or the accumulated delta is zero.
2. Exchanges the accumulated dx/dy to 0, then reads begin/end. It needs both in RAM, `end > begin` and less than 64 entries.
3. Walks the entries and picks the first object whose yaw copies are finite, within 0.5 rad of each other and |yaw| <= 7, and whose pitch copies are finite and in [-1.6, 1.6]. If none, return.
4. Adds `dx*SENS*YAW_SIGN` to all 3 yaw copies (wrapped to [-pi, pi]), and `dy*SENS*PITCH_SIGN` to all 3 pitch copies (clamped to [PITCH_MIN, PITCH_MAX]).
5. Logs once per new object address: `[kbm] cam obj=0x%08x vtable=0x%08x yaw=%.3f pitch=%.3f`.

## Acceptance
- With PS2X_KBM=0 nothing changes.
- Without a click into the window, nothing changes either.
- The gamepad and keyboard keep working; free cam keeps working.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task KBM1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM1 FINISHED ===` (or `=== TASK KBM1 BLOCKED ===`) on its own line.
