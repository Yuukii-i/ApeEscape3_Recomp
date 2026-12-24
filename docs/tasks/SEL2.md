# SEL2: cards and titles for Spike and Jimmy in the character room

Implement this now. Tag `// FEAT-SEL2`. Files: `PS2Recomp/ps2xRuntime/src/lib/dev/select_room.cpp`; for the file check only,
`dev/player_registry.cpp` and `Kernel/Stubs/VfiArchive.h` (included by RPC.cpp alone). No other file. DO NOT build, run the
game or commit. Do not open C:\reference. Facts below were read from the game's code [INFERRED].

## Ground truth
- The room's menu file gets three more layouts: `select_title2` (values 0 "Who will you play ?", 1 "Play Spike ?",
  2 "Play Jimmy ?"), `select_s_spec` and `select_j_spec` (part names as in Kei's: `specBoy`, `stampBoy`, `copyBoy`).
  All three sit where Kei's do (card on the right).
- Setup builds a card like this (0x4D20B0..0x4D2160, Kei's at 0x4D1FF4..0x4D20AC), `mgr = 0x4D259C()`:
  card = alloc 0x41B800(0x1C); group = alloc(0x1C), its words 0..0x14 zero; card+0 = group;
  layout = 0x38FCC4(mgr, name, "/etc/charselect" at 0x6DE510, string at 0x6DE530); 0x38D2DC(group, layout);
  0x38D610(group, 0x12); 0x38DA5C(group, 0xC); 0x38D280(group); card+8 = float at 0x6DE5F4 (starts out);
  card+0xC = 0; card+4 (byte) = 1; card+0x10 = float at (*(u32*)group)+8 minus float at 0x6DE5F8; card+0x14 (byte) = 0;
  card+0x18 = 0x38E4BC(group, "stampBoy" at 0x6DE560).
- Title panel (0x4D1F10..0x4D1FFC): panel = alloc(0x14); group and layout as above with `select_title2`;
  panel+0xC = 0; panel+4 = 0x38E4BC(group, "doti" at 0x6DE538); panel+8 = 0x38E4BC(group, "question" at 0x6DE540);
  panel+0x10 (byte) = 0.
- Teardown of each: 0x38D4FC(group), free 0x41A3B0(group), free(object).
- Card draw 0x4D14FC slides to the right (Kei), 0x4D1610 to the left (Yumi). A card that is "out" for Yumi's function would
  be visible with Kei's layout, so our two cards are ONLY ever drawn with 0x4D14FC.
- The picked states (0x204604, 0x204BB4) and the fade state 0x20427C draw panel `*(0x647800)`, Kei's card `*(0x647804)`
  and Yumi's `*(0x647808)` themselves, set both card flags to 0 on entry and write the byte panel+0x10.

## Do
1. After pair 2 is built, make the two cards and the panel (flags 0 = out). The name strings need guest memory: allocate a
   small block, free it in the teardown. Any null pointer: free what was made, log one line, and run on without our cards
   (today's behaviour). Only try when `ui.pck.sz` itself was replaced: let the registry also answer for one file
   (`ps2xReplacementInstalled("etc/charselect/ui.pck.sz")` or similar); the folder answer keeps working as it does now.
2. Our looking state: Spike's or Jimmy's card in (flag 1) when he is looked at, all other cards out. Draw all four cards
   every frame. For Spike and Jimmy draw our panel (value 1 / 2) in place of the game's, for Kei and Yumi the game's.
   The byte panel+0x10 of the game's panel is the master: copy it to ours before ours is drawn.
3. Picked states with pair 2: while the original runs, `*(0x647800)` = our panel (value 1 / 2) and `*(0x647804)` = the picked
   character's card, put back afterwards, and copy panel+0x10 back to the game's panel. Extend the existing guard object.
   `0x647808` stays Yumi's.
4. Do NOT hook the fade state 0x20427C: it waits on another guest thread, and driving it from a hook hangs the game.
   The panel and card pointers are swapped once when the pick is final and put back at the teardown.
5. Teardown frees our cards and panel before the original runs; `forgetRoom` clears the pointers.
6. One log line `[room] cards ok` or `[room] cards off: <why>`.

## Reply (10 lines at most)
Line ranges, deviations, risks. Say what happens if a picked state yields in the middle of the original call.
