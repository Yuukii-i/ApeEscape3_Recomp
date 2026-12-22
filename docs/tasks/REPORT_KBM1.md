Task KBM1

Implemented native mouse camera and mouse gadget buttons (`FEAT-KBM1`) across the three specified files:

- [Pad.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp):
  - Added file-scope atomic KBM state (`g_kbmCaptured`, `g_kbmAccDx`, `g_kbmAccDy`, `g_kbmLeftClickNs`, `g_kbmRightHeld`, `g_kbmRightPressNs`) and one-time environment config (`PS2X_KBM`, `PS2X_KBM_SENS`, `PS2X_KBM_YAW_SIGN`, `PS2X_KBM_PITCH_SIGN`, `PS2X_KBM_PITCH_MIN`, `PS2X_KBM_PITCH_MAX`, `PS2X_KBM_SPIN_RPS`, `PS2X_KBM_PULSE_MS`).
  - Implemented `ps2xKbmSetCaptured`, `ps2xKbmCaptured`, `ps2xKbmAddMouse`, `ps2xKbmLeftClick`, `ps2xKbmSetRight`, and `ps2xKbmApplyCamera`.
  - Added `kbmApplyPad(state)` for port 0 at both input sites (before `isPadPathRead()` replay and before `PS2X_INJECT_PAD` injection) to pulse `rx=0x80, ry=0x00` for `PULSE_MS` on left click or spin clockwise at `SPIN_RPS` while right button is held.
  - `ps2xKbmApplyCamera` exchanges accumulated deltas, walks the camera list (`0x647A78`..`0x647A7C`, `< 64` entries), finds the first valid camera object, updates all 3 yaw (`+0x230/+0x234/+0x238`, wrapped to `[-pi, pi]`) and 3 pitch (`+0x24C/+0x250/+0x254`, clamped to `[PITCH_MIN, PITCH_MAX]`) copies, and logs once per new object address.
- [ps2_sdl_platform.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp):
  - Added `extern` declarations for the KBM functions.
  - Handled left click to capture mouse when uncaptured (without triggering gadget pulse), left click to call `ps2xKbmLeftClick()` when captured, and right button to call `ps2xKbmSetRight(down)` when captured (preserving free cam / lamp behavior).
  - Forwarded `SDL_EVENT_MOUSE_MOTION` deltas to `ps2xKbmAddMouse` when captured and free cam is not active.
  - Released capture and right-hold on non-repeat `SDL_SCANCODE_ESCAPE` and `SDL_EVENT_WINDOW_FOCUS_LOST`.
  - Updated relative mouse mode logic to `(ps2xFreeCamWantsRelativeMouse() || ps2xKbmCaptured()) && !ps2xSdlImGuiWantsMouse()`.
- [EeScheduler.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/Kernel/EeScheduler.cpp):
  - Declared `extern void ps2xKbmApplyCamera(uint8_t *rdram);` and called `ps2xKbmApplyCamera(m_rdram)` in `EeScheduler::processEvent` under `VBlankStart`.

Note: Per task instructions, no terminal commands, builds, or game runs were executed.

STATUS: DONE
