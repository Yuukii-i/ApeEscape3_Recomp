# Open issues

Playtest from the start, 2026-12-07 (plain graphics, aspect fill, 1080p). Screenshots are local only, in
`logs/playtest_1207/` (game-derived, never commit). Log: `logs/play_1207_2058_err.txt`.

| # | Issue (as reported) | Where | Shot | Status |
|---|---|---|---|---|
| 1 | Some 2D elements still assume 4:3: the edge of the 4:3 picture is visible | e.g. shop menu backdrop | 13 | shop fixed (T120); clipped animations fixed (T124/T125, user confirmed); other screens as reported |
| 2 | Some transitions are still missing | various | | results-screen TV power-off fixed (T126-T143, user confirmed); others open |
| 3 | UI flickers a few times during transitions/animations before staying still | mostly level start | | open |
| 4 | In-engine cutscenes: UI broken (large black rectangles) | cutscenes | 9 | open |
| 5 | In-engine cutscenes: geometry flickers constantly | cutscenes | | open |
| 6 | In-engine cutscenes: very bad performance | cutscenes | | open |
| 7 | Boss cut-ins missing: only a black square that blinks away | boss intro | | open |
| 8 | Enemies still missing | castle | | open |
| 9 | Geometry missing unless the camera looks straight at it | castle and others | 10 vs 11 | open |
| 10 | Some objects or zones stop drawing further geometry | e.g. street level | 16 | open |
| 11 | One monkey has mesh explosions, reproducible: lasts while the game draws it, also off camera | castle | 12? | open |
| 12 | Car monkeys frozen in place, no reaction when hit | car area | 14, 15 | cause found (H-T123); local one-site patch, full fix pending |

To check (found while fixing 1, not reported): in widescreen the 2D layer is placed with square pixels
(scaleToShader = (h/448)*512/w), so a full 512x448 screen covers 8:7, narrower than the 4:3 a TV would show.
Compare a menu against PCSX2 before changing anything.

Menus stay 4:3 by design (user rule, 2026-11-26); backdrops, HUD, transitions and effects should be widescreen.

Notes [INFERRED]:
- 1 and 4: the black rectangles in shot 9 end at the same horizontal positions as the shop backdrop in shot 13,
  so they may share a cause. 7 may be related to 4.
- 9: still happens in 4:3, with PS2X_EEDC=0 and with the software renderer [user, 2026-12-07]. So NOT widescreen,
  NOT the hand-translated graphics code, NOT the new renderer. Next: same spot in PCSX2 (does the real game draw
  it?), then compare the game's visibility tests there. 10 not yet checked.
  [CONFIRMED pcsx2, user screenshot] The real game draws the wall at this angle, and also enemies on the bridge
  that the port lacks (8). The real game calls testFrustumAabb 0x3BA898 (VU0 programs 0x4B0/0x348) there.
  Ruled out: VU0/VU1 shortcuts, async threads, software renderer, testFrustumAabb, testSphereAabb (H-T121, H-ISS9).
  Left: translated EE code, base VU/VIF emulation, or something never called.
- Older notes for the same bugs: 8 = C445 (guest never submits far enemies, checked with GS dumps 2026-11-28),
  11 = C447 (knight cape / ears / slingshot physics), 12 = C442.

## Batch for the next full rebuild (runtime headers; several hours)

- FPU compare macros (ps2_runtime_macros.h) must use PS2 semantics: 0x7FFFFFFF is the largest ordinary number,
  no NaN/Inf, denormals are zero. All 16 FPU_C_* variants. Fixes 12 for good; may affect 8-11, 2 [INFERRED].
- PS2_VSQRT / PS2_VRSQRT use host sqrtf and have the same problem.
- After it, remove the PROBE-T123 one-site patch and re-test every open issue before investigating further.
