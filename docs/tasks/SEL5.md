# SEL5: "which voice?" window in the character room

Implement this now. Tag `// FEAT-SEL5`. File: `PS2Recomp/ps2xRuntime/src/lib/dev/select_room.cpp` only. No headers, no build, no
run, no git changes, no instruction words or disassembly in comments, no AI attribution. Do not open C:\reference.

## Goal
Picking Spike in the room first slides in the same small window as in the pause menu (layout `cs_voice`: PS1 / Ape Escape 2).
OK on a voice goes on with the pick as today, with that voice for his two lines and for the game. Cancel closes the window.

## Facts
- `cs_voice` is in the always loaded menu file. The room's layout manager (0x4D259C) is the same object as the pause menu's, so
  makeGroup finds it with a2 = 0x6F3938 and a3 = 0x6F3940 in place of kMenuDirName / kMenuFindArg (give makeGroup these two as
  parameters). Layer 0x12 has enough picture places. It only exists when `ps2xUiPackActive()` (IsoDisc.cpp) is true.
- char_select.cpp shows how the window works: collectParts (classification), readPageKey, drawGroup (colours, slide, name bounce
  and bob), stepBob and the page counter (0..10, step = float at 0x6F629C, 0.5 when not in 0.05..2). Copy what is needed into
  select_room.cpp in the smallest clean form; do not change char_select.cpp and do not include it.
- Sprites are drawn only in frames where flag 8 was set, so a closed window needs no extra work.
- Pad codes of 0x38AA78 as used in lookState: 1 up, 2 down, 3 left, 4 right, 5 OK, 6 cancel. It is read once per frame.

## Do
1. Build the group in buildCards after the panel (created last = drawn in front), free it with the cards, clear it in forgetRoom.
   When it cannot be built: one log line `[room] voice window off: <why>`; everything then works as today.
2. lookState: OK on Spike with the window available: OK sound, open the window (cursor on the voice chosen last in this room,
   first time on the active voice set: `spike_ae2` -> 1, else 0). No setState yet. While it is open or sliding: camera, cards and
   characters keep running, left/right/OK do not reach the room.
   Input only when the counter is 10: up/down move (kSoundCursor when it changed), OK -> kSoundOk, remember the voice, then exactly
   the code that picks today; cancel -> the room's cancel sound, close. The counter runs back to 0 in either case; the window may
   finish sliding out while the picked state runs (draw it from pickHook too), and no input is taken from it any more.
3. The remembered voice replaces ps2xGetVoiceSet() in pickHook's line choice (set 3 for Ape Escape 2, else 2) and gives the name
   for ps2xApplyWhoNow ("spike" / "spike_ae2"). Without the window: today's behaviour.
4. Coming back from a cancelled pick: window closed, Spike still looked at. Entering the state fresh: window closed.
5. Cursor cell yellow edge; nothing is "in use" here. Log `[room] voice window open|cancel` and `[room] voice 'spike'|'spike_ae2'`.
6. PS2X_ROOM_VOICE=0 leaves the window out.

Cancel sound: 0x006F1B60 (the game's common cancel sound, played like kSoundOk).

## Reply (12 lines at most)
Line ranges, deviations, risks, what you could not verify. State plainly that nothing was built.
