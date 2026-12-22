# Task KBM5 - raw mouse camera: own yaw/distance state, game camera only for walls

Implement this now. Write your report to docs/tasks/REPORT_KBM5.md (NOT docs/REPORT.md: another task uses it). Use
ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT
commit. Edit only PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp (no header; another agent is editing
gs_frontend.cpp at the same time: do not touch it). Mark new lines // FEAT-KBM5.

## Ground truth
- Camera list 0x647A78/0x647A7C; player camera object vtable 0x6B19A8, name "player_camera" at +0x10, eye +0x30,
  target +0x40. Yaw +0x230 (target, game auto-follow drifts it), +0x234 (rate-limited follower), +0x238 (derived,
  rewritten every frame). Pitch +0x24C..+0x254, range [-0.96, 1.2217]. The game eye glides to the yaw over many
  frames in a straight line (distance 55 -> 46 during a turn: chord). Rest distance ~55 (tween value; obj+0x280
  is the suspected rest distance [INFERRED, verify by reading it next to the measured eye distance in the log]).
- Current code (Pad.cpp 142-354): ps2xKbmApplyCamera adds mouse deltas to the GAME's yaw/pitch fields;
  ps2xKbmViewOverride (called from the lookAt hook in dev/free_cam.cpp with eye/fwd) rebuilds eye from yaw
  +0x230 and h = horizontal length of the GAME's eye->target vector.
- User report after KBM4: not raw, limited by what the game camera can do; fast flicks make the view zoom into
  the character "as if it hit a wall"; the view still lags behind the mouse.
  Causes [INFERRED]: (1) h comes from the lagging game eye (chord) -> zoom-in on flicks and fake wall hits;
  (2) yaw is read back from game memory, which the game's auto-follow and rate limits keep changing.

## What to build (raw mode, PS2X_KBM_RAW default on; PS2X_KBM_RAW=0 keeps the old path)
1. Host-owned state: s_yaw, s_pitch, s_dist, s_camObj. Initialise from the matched player_camera object
   (+0x230, +0x24C, |target-eye|) when capture starts or the object changes. After that, ONLY mouse deltas change
   s_yaw/s_pitch (same sensitivity, signs, invert options and pitch clamp as today). Never read yaw back.
2. Every lookAt call while captured: write s_yaw into +0x230, +0x234 and +0x238, and s_pitch into +0x24C,
   +0x250, +0x254, so the game's own follower, auto-follow and movement direction agree with the view.
3. Distance: desired = rest distance (read obj+0x280 if it holds a sane value 20..200, else 55; log which).
   gameDist = |target - gameEye| (3D). Angle between the game eye direction (horizontal) and our yaw direction:
   if < 12 deg the game eye has caught up -> wallDist = min(desired, gameDist); else keep the last wallDist.
   s_dist: drops to wallDist immediately, grows back toward desired at most 150 units/s (frame dt from a steady
   clock, clamp dt to 0.05 s).
4. View: elevation e = atan2(gameFwd.y, horizontal length of gameFwd) taken from the game (angle only, not
   length). fwd = s_dist * (cos e * sin s_yaw, sin e, cos e * cos s_yaw); eye = target - fwd. Keep the game's
   target (look-at point) as is.
5. Log every 2 s: `[kbm5] yaw= pitch= dist= desired= gameDist= ang= rest@280=`.
6. Keep the KBM4 object matching (vtable + name + eye/target within 2.0). If no match: return false (game view).

## Acceptance (user)
- Fast flicks turn the view instantly without zooming in; no lag behind the mouse; walls still pull the camera
  in; character moves relative to the new view.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/tasks/REPORT_KBM5.md:
first line `Task KBM5`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a
STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM5 FINISHED ===` (or
`=== TASK KBM5 BLOCKED ===`) on its own line.
