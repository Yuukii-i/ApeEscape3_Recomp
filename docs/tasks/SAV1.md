# Task SAV1: a save remembers the character and shows their face. Implement now.
Edit ONLY PS2Recomp/ps2xRuntime/src/lib/dev/player_registry.cpp and .../dev/dev_console.cpp. No headers, no build, no run, no git changes, no instruction words or disassembly in comments, no AI attribution. Do not open C:\reference. Mark additions // FEAT-SAV1.
Follow the hook style of itemMakeHook in player_registry.cpp (lookup, replaceFunction, pass through when ctx->pc is not the function address, log on failure). For guest calls from a hook use the same pattern as callGuest in char_select.cpp (own copy, scratch stack, ctx saved and restored; a hook's return registers are always those of the original). A hooked original may yield and be re-entered at another pc: do the "after" work only when the original really returned (ctx->pc == the caller's ra), as itemMakeHook / char_select.cpp do.

## Facts (guest)
Characters: main character word 0x649910 (0 boy, 1 girl); ps2xCurrentWho(rdram) gives kei / yumi / spike / spike_ae2 / jimmy.
Save slot buffer, 0x2800 bytes: +0 checksum, +4 magic 0x334753, +8 used flag (0 = empty), +0xC packed size, +0x10 packed data, then zeros to the end.
Checksum = standard reflected CRC-32 (poly 0xEDB88320, start 0xFFFFFFFF) WITHOUT the final inversion, over the 0x27FC bytes from +4.
- pack 0x5319A8 (a0 buffer, a1 data, a2 size): fills the buffer and checksum. a1 = 0 makes an empty one.
- row 0x530544 (a0 = obj): fills the details of the slot under the cursor. slot = word at obj+0x70 (0..5); buffer = word at (word at obj+4) + slot*0x10 + 0x48. It loads that save into the live data for a moment and restores the player's own data before it returns.
- frame 0x2B4904 (a0 = layout object, a1 = guest string, f12 = step): picture step of a named part. The row function uses it with (word at obj+0xC, "face" = 0x6F1DB0) and (word at obj+0x10, "jacket" = 0x6F2170); steps 0 = Kei, 1 = Yumi. Our new pictures: 2 = Spike, 3 = Jimmy.
- finish 0x52F9DC (a0 = card object): the save/load screen closes. If word at a0+0x10 is 0 nothing was open. The byte at (word at a0+0x34) != 0 means a save was really loaded and stays live; otherwise the player's own data is put back.

## Hooks
1. pack: after the original, when a1 != 0, the used flag is not 0 and packed size <= 0x27E0: write a 16-byte tag at buffer+0x27F0: "AE3W", u32 version 1, u32 id, u32 0; recompute and store the checksum. ids (stable, never renumber): 1 kei, 2 yumi, 3 spike, 4 spike_ae2, 5 jimmy. Take a0/a1/a2 before the original runs. Log `[save] tagged '<who>'`.
2. row: after the original: validate slot 0..5, the pointers, magic and used flag. Tag valid only with "AE3W", version 1, known id. If valid and id is 3 or 4 -> step 2, 5 -> step 3: call frame for face and jacket (only when ps2xReplacementInstalled("etc/memorycard/ui.pck.sz")). Remember s_rowSlot and s_rowWho (empty string when there is no valid tag). Empty slot: forget both. Do not touch the current character here.
3. finish: before the original read whether a save was really loaded (null-check both pointers). After the original, if so: who = s_rowWho; if it is empty, or its boy/girl does not match the live word 0x649910, use "yumi"/"kei" from that word. Apply it with the existing function in dev_console.cpp that the select room uses (the one ending just before ps2xCurrentWho: sets the voice set, the pending bank and the main character word). Log `[save] loaded slot <n> tag '<tag or none>' -> '<who>'`. Clear s_rowSlot / s_rowWho in every case.
   For kei that function must switch the set back to Kei's when another set was active: check kWhoRoster / whoNeedsVoiceSet does so, and say what you found. Change dev_console.cpp only if it is needed.
Bounds: use the same guest address masking and range checks as the rest of the file. Switch: PS2X_SAVE_WHO=0 leaves all three hooks out. One log line `[save] install ok`.

## Report
Re-read your whole diff once against this spec. Reply in <= 20 lines: what you could not verify, where the spec did not match the code. State plainly that nothing was built.
