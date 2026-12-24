# LS4: runners on the empty black or white screen of every area load (implement now)

User rule: the runners are there so nobody stares at an empty black or white screen. They must NOT replace or cover the game's own transitions
(fade-out, briefing tunnel, swirl): those play in full. Builds on dev/loading_screen.cpp (FEAT-LS2/LS3, works in game). Mark `// FEAT-LS4`.
.cpp files only, NO header edits, no build, no run, no commit. Paths under PS2Recomp/ps2xRuntime/src/lib/.

## Facts
- Every area (level, door, hub, retry) starts in 0x4DDFA4, already wrapped by devConsoleSceneStartWrapper (dev/dev_console.cpp ~2203); a0 = scene object,
  stage name = 32 chars at a0+0x10. The first fresh devConsoleAreaUpdateWrapper call after it = the area runs (hook exists: ps2xLoadScreenAreaRunning).
- When a load blocks, the game's last picture is a full-screen fade at alpha 128, black or white [HYPOTHESES TR6, 5 of 5 long loads].
- Level entry: the tunnel (another scene kind) runs at 60 fps and ends in 0x4DDFA4 of the level; the freeze comes after it (log play_1224_1453).
- Fade test: t1IsFadeBatch (gs/gs_frontend.cpp) and t1CountUsedFades (render/rd_view.cpp ~3519, used at ~5533 and ~10558 on g_rdGpu.local2dBatches +
  local2dScratch = the 2D list of the shown picture, window thread).
- Pausing the guest: Kernel/EeScheduler.cpp ~2819-2862 waits at VBlankStart while ps2xLevelHoldActive(), and keeps the sound chip running.

## Do
1. rd_view.cpp: `bool ps2xRdShownFade(int &alpha, int rgb[3])` for the window thread: the strongest full-screen fade in the 2D list of the picture now
   shown, with its colour (vertex colour; take the blend mode into account so the result is what the fade turns the screen into). False if none.
2. loading_screen.cpp: a second style "bare" next to the present "cover" style (used by the character change; its look stays the same):
   no background of our own; the game's picture stays (present kind 2, normal path). Begin gets a style argument in place of `light`;
   PS2X_LOADSCREEN_LIGHT=1 keeps working for the cover style. Runner tint: black if the fade colour's brightness is above 50%, else white. Effects untinted.
3. Bare flow: Begin at a fresh 0x4DDFA4 call (not on a resume inside the body) when no loading screen is active. Runners fade in (0.12 s) only while
   the shown fade is >= 0x78; no such fade = show nothing. When the area runs: hold the guest (below) until the runners have been visible for the
   minimum time, fade them out (0.15 s) with the guest still held, THEN release the guest, so the game's opening transition starts on a clean screen.
   Never shown = no hold, end at once. If the fade drops below 0x78 while runners are visible, fade them out at once and release.
4. Minimum time: 1.0 s for a door (same text before the last '_' as the previous stage, but a different name), 1.5 s for all others. Remember the previous
   stage name in the wrapper.
5. Cover style: once the area has run and 3 new frames came, also hold the guest until the 1.5 s are over, and release it when the fade-out starts.
6. `bool ps2xLoadScreenHoldGuest()`: OR it into the EeScheduler wait (all conditions of that wait). Must become false on Cancel, timeout, exit and stop
   request, and never stay true longer than 2.5 s in one load. Deadlock check: the release may not depend on new guest frames.
7. Hero for the runners: ps2xCurrentWho(rdram), as in the reload.
8. Switch PS2X_LOADSCREEN_AREAS=0 = only the character change/reload as before.
9. Logs: `[load] bare from=woods_a to=woods_b door=1 fade=128 rgb=0,0,0 min=1000`, the existing begin/first picture/end lines with `held_ms=`, one line when nothing
   was shown and why, and for finding the other loads: `[load] gap ms=.. fade=.. rgb=.. stage=..` for every pause of 300 ms or more between new game frames.
10. Idle cost stays one atomic read per loop, plus the gap clock.

## How to finish
Overwrite docs/tasks/REPORT_LS2.md (<=30 lines: files, line ranges, decisions, doubts), first line `Task LS4`, last line `STATUS: DONE` or
`STATUS: BLOCKED - <why>`.
