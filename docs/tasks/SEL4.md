# SEL4: the picked character's voice from the level briefing on

Implement this now. Tag `// FEAT-SEL4`. File: `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` only. DO NOT build, run the game
or commit. Do not open C:\reference. Facts were read from the game's code [INFERRED] unless marked.

## Ground truth
- [CONFIRMED user, 2026-12-24] After a pick in the character room the briefing before the tutorial still speaks with Kei's
  voice; from the level on the voice is right.
- [CONFIRMED log play_1224_1719] The voice bank is replaced at the level's scene start; the briefing scene runs before that and
  loads no voice file of its own.
- Slot 0 of a scene's vtable is its start function: level 0x4DDFA4 (`kSceneStartFn`, vtable 0x6ADE10), briefing 0x4E5E54
  (vtable 0x6AE2A8). Both are only reached through the vtable, a0 = the scene object.

## Do
1. Hook 0x4E5E54. On a fresh start (`ctx->pc` is the entry, `s_whoState` Idle) with `s_whoRoomSet` not empty: move it to
   `s_whoChainSet`, clear it, and run the same bank replacement as `devConsoleRunVoiceSwap`, then the briefing's original start
   exactly once. Otherwise run the original.
2. Make `devConsoleRunVoiceSwap` work for either scene start: remember which entry and which original the running chain belongs
   to (statics set when the chain starts), and use them wherever it uses `kSceneStartFn` / `s_origSceneStart` today (return
   addresses, PS2_DCALL second arguments, final pc, the error path). A chain is resumed only by the wrapper of its own entry.
   Watch for resumes inside the briefing function's body (pc other than the entry): pass those straight to the original.
3. No loading screen call and no reload handling in the briefing wrapper. The level's wrapper keeps its behaviour, including the
   swap there when `s_whoRoomSet` is still set (no briefing in between).
4. Extend the existing log line with the place: `[who] voice bank replaced set='..' mc=.. at=briefing|level`.
5. If 0x4E5E54 cannot be hooked, log one line and keep today's behaviour.

## Reply (8 lines at most)
Line ranges, deviations, risks. Say whether anything between the room and the briefing can start a reload while a set is pending.
