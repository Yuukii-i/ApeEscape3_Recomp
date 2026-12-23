# Open issues

Playtest from the start, 2026-12-07 (plain graphics, aspect fill, 1080p). Screenshots are local only, in
`logs/playtest_1207/` (game-derived, never commit). Log: `logs/play_1207_2058_err.txt`.

| # | Issue (as reported) | Where | Shot | Status |
|---|---|---|---|---|
| 1 | Some 2D elements still assume 4:3: the edge of the 4:3 picture is visible | e.g. shop menu backdrop | 13 | shop fixed (T120); clipped animations fixed (T124/T125, user confirmed); other screens as reported |
| 2 | Some transitions are still missing | various | | results-screen TV power-off fixed (T126-T143, user confirmed); others open |
| 3 | UI flickers a few times during transitions/animations before staying still | mostly level start | | FIXED (user, 2026-12-23) |
| 4 | In-engine cutscenes: UI broken (large black rectangles) | cutscenes | 9 | open |
| 5 | In-engine cutscenes: geometry flickers constantly | cutscenes | | open |
| 6 | In-engine cutscenes: very bad performance | cutscenes | | open |
| 7 | Boss cut-ins missing: only a black square that blinks away | boss intro | | open |
| 8 | Enemies still missing | castle | | FIXED 2026-12-23 (H-MOVN-UPPER, user confirmed castle and ciscocity) |
| 9 | Geometry missing unless the camera looks straight at it | castle and others | 10 vs 11 | FIXED 2026-12-23 (H-MOVN-UPPER, user confirmed castle and ciscocity) |
| 10 | Some objects or zones stop drawing further geometry | e.g. street level | 16 | FIXED (user, 2026-12-23, build with all movn/movz places repaired) |
| 11 | One monkey has mesh explosions, reproducible: lasts while the game draws it, also off camera | castle | 12? | fixed 2026-12-23 (FIX-VUQ1); if it returns see H-VUQ in HYPOTHESES.md |
| 12 | Car monkeys frozen in place, no reaction when hit | car area | 14, 15 | FIXED (user, 2026-12-23, build with all movn/movz places repaired) |

Long playtest, 2026-12-18 (56 min, plain graphics, normal exe, log `logs/longrun_1218_2154.txt`):

| # | Issue (as reported) | Where | Status |
|---|---|---|---|
| 13 | Speed: not okay on Silent any more, under 50 fps on Turbo in several spots | western_a/d, seaside_a, ciscocity_a/b, onsen, halloween_f, studio | PARTLY DONE (user, 2026-12-23): much fixed, may need more |
| 14 | Memory constantly over 2 GB; one spike to 5.3 GB | levels 2.4-3.3 GB | movie growth fixed (MEM1/MEM1b, flat at ~950 MB); level use open |
| 15 | Level briefing letters do not leave the screen | level briefing | open (widescreen) |
| 16 | Monkey names not at the edge of the screen | in level | FIXED 2026-12-23 (FIX-UI17, user confirmed) |
| 17 | Monkey icon gets split | level briefing | open |
| 18 | An angry monkey's grasp can sometimes be escaped | in level | open, compare with PCSX2 |
| 19 | Morph menu shows the selected morph as if the menu were 16:9 | morph menu | open (widescreen) |
| 20 | Mesh explosions: knight monkeys, superman monkeys, slingshot | in level | fixed 2026-12-23 (FIX-VUQ1), user saw none; random bug, if it returns run with PS2X_SIM_LOG=1, press F12 and see H-VUQ in HYPOTHESES.md. History: same as 11. BIG1 build (2026-12-20): slingshot still explodes; cape monkeys (knight/super) did not explode in one test but user says NOT fixed, just not seen; treat all three as one cause (cloth/string physics, C447) |
| 21 | Pause menu has no background when looking at a sun sprite | pause | FIXED 2026-12-23 (H-PSUN3, user confirmed) |
| 22 | Results screen: 2D UI does not cover the whole screen, an effect goes beyond it | results | open (widescreen) |
| 23 | Distant things not drawn properly | ciscocity | FIXED 2026-12-23 (H-MOVN-UPPER, user confirmed castle and ciscocity) |
| 24 | Monkey radar: the monkey preview gets corrupted by random things every few seconds | monkey radar (studio test, 2026-12-20) | FIXED (user, 2026-12-23) |
| 25 | TV studio logic slowdown not seen in the 2026-12-20 23:58 run (58 game frames/s) | studio | recheck later with a full monkey load; user does not trust one run |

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

## 2026-12-20 (user) TV studio slows the game logic
- TV studio: fps stays up but the game logic runs slower (slow motion). User's guess: the in-level TV screens (render-to-texture); the monkey radar, which also shows a screen, slows the game too. Earlier audit (docs/PERF_AUDIT_1219.md): in the TV studio the game thread waits ~33% of the time, not CPU-bound. Order (user): bench -> RAM use -> TV studio.

## 2026-12-20 (user) two new visual bugs, seen in today's builds (BIG1 / OPT4+IOP1)
- FIXED (user, 2026-12-23): UI textures (mostly) suddenly turn very sharp at some point during play (lose their smoothing). When it starts is unknown. Suspects: texture cache eviction/re-creation losing the sampler/filter state (FIX-MEM1 / content budget path), or a filtering flag taken from a stale state slot.
- Level select (run logs/play_1220_2203.txt, MEM_LOG run, current build): in the level previews the level title is drawn twice, one copy slightly above the other. Suspects: a 2D element drawn twice (widescreen 2D handling of animated elements, PR #31), or today's math/packet changes (BIG1 float rules, OPT4 scratchpad shortcut in ee_gfx_decomp.cpp). Check first whether ps2EntryRunner_pgo_base1220.exe shows it.
- (user follow-up) Sharp textures: random timing, most visible in the gadget UI. Double level title: never seen before today, so likely from today's builds.
- (user) Sharp textures may also be from today: treat both bugs as possible regressions of BIG1/OPT4/IOP1. Check order: SCAN_CHECK run, then ps2EntryRunner_pgo_base1220.exe (no BIG1) and ps2EntryRunner_pgo_big1.exe (BIG1, no OPT4/IOP1) at the same spots.

## UI pass 2026-12-22 (F12 2D dumps, PS2X_RD_2DREASON=1, logs play_1222_2015 / play_1222_2041)
- FIXED (FIX-UI8, user-confirmed 2026-12-22): stage-clear "completely", briefing monkey icon split and "Faster" far (LSEL3 rules ran on every uiTag-17 screen), morph name bubble (uiTag 6 edge-anchored), car race HUD (uiTag 26 centred).
- FIXED (FIX-UI12-14, user-confirmed): level-select arrows, bottom bars, globes and the Level Complete sun; level select is detected by hooking its screen update 0x2B8D34.
- FIXED (FIX-UI15, user-confirmed): coins over 999 split. Cause was our uiTag-6 side rule, not the game. NOTE: F12 [rd2dr] boxes are AFTER the HUD mapping; positions below were read as raw and must be re-checked.
- Monkey name after a catch: uiTag 255 (untagged), glyphs at x 122-157, y 229-255; not moved by the HUD code. Compare the PCSX2 position.
- FIXED (FIX-UI18, user 2026-12-23; the abrupt background switch was not reported separately): LIVE line on the results screen: uiTag 19; line pieces x 91-292, 292-333, 333-420 (y 24-68), glint rectangle (tbp 2ce0/2c80) moves 59-465. The PCSX2 screenshot shows the line reaching both 4:3 edges, so ours may be placed differently. The background also switches image abruptly there (user report, not checked).
- FIXED (FIX-UI16, user-confirmed 2026-12-23): stage-clear words visible while waiting and after sliding out. The game parks them just outside its own picture, which is visible in widescreen; they are now pushed out further as they cross the old edge (PS2X_UI_SLIDEOUT).
- FIXED (FIX-UI19 half-texel inset, widescreen only, user 2026-12-23): Thin dark lines under some UI sprites (e.g. trophy): likely texture edge sampling when HUD sprites are scaled. Not investigated.
- Random 3D texture/geometry glitches for single frames (floor turns flat grey, car turns transparent, shutters/floor get rainbow noise): user screenshots 2026-12-22, hard to reproduce, not investigated.
