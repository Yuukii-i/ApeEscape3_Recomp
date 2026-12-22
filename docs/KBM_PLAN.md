# Native keyboard + mouse (plan, 2026-12-21)

## User's design
- Mouse moves the camera with raw mouse input, written into the game's camera, NOT an emulated stick.
- Left click: use the gadget in the direction the camera faces.
- Right click (held): spin the right stick (circle).
- Context: on a pad, the game turns the camera with the D-pad (keyboard arrows today) and the right stick swings the gadget.

## What exists today [INFERRED code]
- Kernel/Stubs/Pad.cpp:138-190 `applyKeyboardState`: fixed raylib key map (arrows = D-pad, ZXCV = face buttons, Q/E = L1/R1, 1/3 = L2/R2, Enter = Start, RShift = Select, WASD = left stick). No mouse, no right stick on the keyboard.
- platform/ps2_sdl_platform.cpp: SDL events, relative mouse mode and mouse deltas already work for the dev free camera (dev/free_cam.cpp: ps2xFreeCamAddMouseDelta, ps2xFreeCamWantsRelativeMouse).
- dev/free_cam.cpp hooks the camera function 0x406558 (caller ra 0x359F30) that writes the main view matrix 0x785B70. This is only the OUTPUT matrix: overriding it would desync movement and aiming, which use the game's own camera angle.

## Plan
1. PCSX2 (ground truth): find the camera controller state: the yaw (and pitch, if any) the D-pad changes, which function writes it each frame, and whether the game pulls it back behind the player (auto-follow).
   - Method: memory_diff of a level state while the camera turns with the D-pad.
   - Record the result in golden_pcsx2.md.
2. Mouse camera: each game frame, add mouse dx/dy (times a sensitivity) to that yaw/pitch, either right after the game's camera update or through a hook on the function that writes it.
   - The D-pad still works.
   - Relative mouse mode while the game window has focus. Esc or the pause menu frees the cursor.
3. Left click: press the right stick straight "up" for a short pulse. The game reads the right stick relative to the camera, so up = the camera's facing direction.
   - Aim-mode gadgets (slingshot / first person) need a separate mouse-aim mode later.
4. Right click held: right stick traced around a full circle (speed tunable).
5. Key map in the config file with defaults:
   - WASD move, Space jump (Cross), Shift crouch (R2?), E/Q gadget cycle or the face buttons.
   - Exact defaults to decide with the user after step 1.
6. Gamepad input stays as is; the two can mix (the last device used wins on the sticks).

## Open
- The camera variables (step 1) decide whether step 2 is a memory write each frame or a hook.
- The gadget-select keys and the jump/crouch keys.

## Measured right-stick spin (2026-12-21, all pad recordings in logs/, script scratchpad spin.py)
- 837 spins of at least one full turn; 747 of at least 2 turns.
- Speed: median 3.99 rev/s, range 0.62-11.8 rev/s, assuming 60 pad reads/s. That is about 24 degrees per game frame at the median; the game reads the stick once per frame, so per frame is what it sees.
- Long sustained spins: 10-20 s at 3.7-6.4 rev/s.
- The stick is at full deflection (avg magnitude 1.01-1.02); every long spin is clockwise.
- Default for right click: a clockwise full-deflection circle at 4 rev/s (24 degrees/frame), tunable in the config.

## Status 2026-12-21 (PARKED by user until the TV studio is fixed)
- KBM2-KBM4 built: entry-0 camera, no copy check, yaw sign -1, pitch [-0.96, 1.2217], mouse applied once per game frame
  at the lookAt hook (free_cam.cpp camHook, ra 0x359F30), raw view direction from obj+0x230 when the shown view matches
  the player_camera's eye/target. User: "feels nicer".
- Open: on a fast flick the camera zooms in toward the character as if it hit a wall. Likely cause [INFERRED]: the
  distance h is taken from the game's lagging eye, which cuts the chord during big turns (seen in PCSX2: 55 -> 46).
  Next idea: use the game's rest distance (tween value 55 at obj+0x280) capped by the game's own h only when the game
  eye is not turning, or find the game's collision distance. Also check wall clipping.
