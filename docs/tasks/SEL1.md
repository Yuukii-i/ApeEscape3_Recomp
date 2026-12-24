# Task SEL1: four characters in the "Who will you play?" room (step 1: room, camera, choosing)

Tag code `// FEAT-SEL1`. Facts below were read from the game's code [INFERRED] unless marked. Cards and titles for Spike and
Jimmy, and their voice lines, are step 2: do not build them now.

## Idea
The game's room draws ONE pair (Kei, Yumi) through a "pair" object. We create a SECOND pair object with the game's own
constructor (Spike in slot 0, Jimmy in slot 1), draw it with the game's own draw function, and replace only the two
"looking at a character" states by one of ours that turns the camera round a ring of four.

## Game facts
- Setup `0x4D1E38`, teardown `0x4D22D8`. State object `0x6477F0` (function pointer at +0, `active` byte at +4); set state with
  `0x38BE60(0x6477F0, fn)` (it clears active). Choosing is over when byte `0x73B244` = 1.
- Pair pointer `0x6477FC` -> 0x50 bytes, 16-aligned: +0x00 / +0x10 position of slot 0 / 1 (x,y,z floats), +0x20 / +0x30 rotation
  (y angle at +4, radians), +0x40 / +0x44 model pointers. Constructor `0x4D2744(pair)` (allocate with `0x41B800(0x50)`), it
  creates a model only when its name exists. Teardown frees the pair block with `0x41A3B0` and nothing else in it.
- Draw + advance `0x4D18C4(pair)`; both models must be non-null. Play `0x4D1724(pair, mode)` for slot 0,
  `0x4D17F4(pair, mode)` for slot 1; mode 0 waiting, 1 highlighted, 2 picked.
- These functions use name strings (32-byte, zero padded) at 0x6DE400, 420, 440, 660, 680, 6E0 (`pl_b_nrm...`) and
  0x6DE460, 480, 4A0, 6A0, 6C0, 6F8 (`pl_g_nrm...`). (0x6DE6E0 and 0x6DE6F8 are short C strings.) Our package holds the same
  names with `pl_s_` (Spike) and `pl_j_` (Jimmy). To make a call work on pair 2: change the letter at offset 3 (b->s, g->j) in all twelve,
  call the original, change back. If a guest call can suspend and resume, make sure the letters are never left changed.
- Camera object at pointer `0x6477F8`: +0x00 position (4 floats), +0x10 target (4 floats), +0x20 angle, +0x24 height (0). Every state does each
  frame: `0x2540E4(*(u32*)0x64943C, pos, target, up=(0,-1,0,?), f12=0)` with vectors passed as 128-bit registers, then
  `0x254094(obj, f12=60.0)` (view angle). Read recomp_source/sub_00205150_* for the exact register use (find the function by
  its file name, read at most 120 lines at a time) and do the same.
- States: `0x2065E4` opening glide (position goes 0x73B380 -> 0x73B390, target 0x73B3A0; each a 4-float vector filled at first use behind the
  init words 0x73B350 / 358 / 360), then `0x206110` waits: pad code 4 -> `0x205150`, 3 -> `0x205930`. `0x205150` = Kei looked at,
  `0x205930` = Yumi looked at. `0x204604` = slot 0 picked, `0x204BB4` = slot 1 picked: they show the confirmation, on
  yes run counter `0x73B25C` (0x10 picked animation, 0x14 and 0x60 voice line, 0xAA jingle), then go to `0x20427C` fade out;
  on cancel go back to `0x205150` / `0x205930`. `0x204BB4` has its own counter `0x73B26C` (second voice line at 0x7E).
- Pad code this frame: `0x38AA78(0x699D38, 0)` -> v0: 3 left, 4 right, 5 OK, 6 cancel.
- Sound: `0x362178(name)`; names at 0x6DE2B0 (cursor) and 0x6DE290 (OK).
- Panels, called every frame by each state in this order: `0x4D144C(*(u32*)0x64780C)`; the counter panel `*(u32*)0x647800` {+0 group, +4 slot,
  +8 slot2, +0xC value, +0x10 hidden byte}: `0x38D9CC(group,8)`, `0x38F5D4(group,slot,f12=(float)value)`, and if hidden != 0
  `0x38DAC8(group,slot2,8)`; `0x4D14FC(*(u32*)0x647804)` (Kei's card), `0x4D1610(*(u32*)0x647808)` (Yumi's card).
  Card flag byte at +4: 1 = slide in, 0 = out. Value: 0 "who?", 1 Kei's title, 2 Yumi's title.
- Main character word `0x649910` (0 boy, 1 girl); end voice flag byte `0x73B245` (1 boy, 0 girl) read by `0x20427C`.

## Files
1. NEW `ps2xRuntime/src/lib/dev/select_room.cpp` + CMakeLists line next to char_select.cpp. Use the guest-call and hook helpers
   the way char_select.cpp does (lookupFunction / replaceFunction, pc check for resumes).
2. `dev/player_registry.cpp` + `Kernel/Stubs/VfiArchive.h` (this header is included only by RPC.cpp; no other header may change):
   new line `replace <folder> <file> <path under mods/players> <size>`, e.g. `replace etc/charselect character.pck.sz room/character.pck.sz 123`.
   Same checks as `file`. At the end of initialize() the existing entry `debug/us/<folder>/<file>` gets hostData and the new size; not
   found = log and skip. Offer `bool ps2xReplacementInstalled(const std::string &folder)`.
3. `dev/dev_console.cpp`: install call, and a small function that applies a roster entry WITHOUT a reload (voice set + main character word),
   shared with the existing roster code (`kWhoRoster`), for select_room.cpp.

## Behaviour
- `PS2X_SELECTROOM=0`, package not installed, or a null model in pair 2: everything stays original (log why, prefix `[room]`).
- After setup: build pair 2, keep its address; after teardown forget it, free it with `0x41A3B0` BEFORE the original teardown frees the rest.
- Wrap `0x4D18C4`: for the game's pair, first write all four places and turn everyone to the camera (y angle = atan2(cam.x-x, cam.z-z)),
  then draw pair 1 and pair 2. A call for pair 2 itself (see picking) must draw both too, never one pair twice.
  Places: Kei (-44.57,0,4.86), Yumi (-42.07,0,27.9), Spike (-19.58,0,-4.72), Jimmy (-18.40,0,23.64).
- Ring centre (-29.97,_,11.93). View of character k: camera on the line centre->k, D=20 away from k, height H=11; it looks at a
  point beside k at height A=8, turned S=12 degrees to the side so that k stands left of the middle (Yumi: right of it); view angle F=60.
  `PS2X_ROOM_CAM="D,H,A,S,F"` overrides the five numbers. Opening: before the first run of `0x2065E4` let it fill its vectors, then change end
  position and target so the glide ends exactly at Kei's view; keep its start and speed.
- Replace `0x205150` and `0x205930` by one state of ours. Coming from the waiting state: always start with Kei. Coming back from a cancelled
  pick: stay on the character that was picked. Order for "right": Kei, Spike, Jimmy, Yumi, Kei; "left" the other way.
- On entry / each change: old character plays waiting, new one highlighted, cursor sound (not on entry), card flags (Kei: Kei's card in; Yumi: Yumi's
  in; Spike, Jimmy: both out), title value (1 Kei, 2 Yumi, 0 the others).
- Turn: t=0, v=0.08*r (r = `0x38FE84()`). Each frame use t, then: if t>=1 {past=1; t-=v} else t+=v; v*= t>=0.8 ? 0.74 : 0.98; if past v*=0.86.
  Interpolate the ANGLE round the ring the short way in the pressed direction, and position, height and target height linearly. Buttons count only
  when t>=0.99. While a character changes keep drawing everything.
- OK: OK sound, then the game's own picked state: Kei `0x204604`, Yumi `0x204BB4`; Spike `0x204604` and Jimmy `0x204BB4` with `0x6477FC`
  pointing at pair 2 only during that state's calls (wrap both; always restore, also when it suspends). For Spike and Jimmy skip the counter
  values 0x14 and 0x60 (no wrong voice). For Jimmy keep `0x649910` = 0 and `0x73B245` = 1. Play calls on pair 2 use the letter change.
- When the pick is final (the state changes to `0x20427C`) apply the roster entry: kei, yumi, spike (default voice), jimmy. Log it once.
- Logs with `ps2xSafeLog("[room] ...")`: setup result, pair 2 model pointers, each chosen view, the final pick. No per-frame log.

## Rules
Read the code you touch first and match its style. The Open-Ape project must not be opened or copied; everything needed is above or in recomp_source.
No game data or instruction words in code or comments. DO NOT build, run the game, commit, or touch other files.
Report (max 25 lines): files and line ranges, any fact above that recomp_source contradicts, anything unclear, risks.