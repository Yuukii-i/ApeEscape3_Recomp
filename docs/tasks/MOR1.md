# Task MOR1: reload a morph when the character behind it changed

Implement this now. Edit ONLY `PS2Recomp/ps2xRuntime/src/lib/dev/player_registry.cpp`. No header edits. Do NOT build,
run the game, or commit. Do not open C:\reference. Max 12 tool calls. Report in <=10 lines (line ranges touched).

## Bug (confirmed by the user)
Morph as Jimmy, switch to Spike, use the same morph: Jimmy's morph is shown until another morph was used in between.
Cause: guest function 0x00255284 ("point a file slot at a folder") returns early when the slot already holds a folder of
that name. The folder name (`b_nin`) is the same for all boys, but `own` lines in players.txt give each character other files.

## Ground truth (guest function 0x00255284)
- a0 = guest address of a word that holds the slot address; a1 = guest address of the wanted name (32 bytes, zero padded);
  a2 = "now" flag.
- Slot: +0x00 state (u32: 0 empty, 1 requested now, 2 loading in background, 3 loaded), +0x20 guest pointer to the
  directory string (`/player`), +0x30 name (32 bytes), +0x50 path string (64 bytes, used by the release code).
- State 3 or 2 with an equal name: returns early. With a different name: releases the old files through the PATH (+0x50),
  then stores the new name and requests it. So zeroing the 32 name bytes makes the game itself release and reload.

## What to write (style and helpers of this file; comments marked FEAT-MOR1)
1. `constexpr uint32_t kSlotRequestAddr = 0x00255284u;` plus offsets, and `s_origSlotRequest` next to the other `s_orig...`.
2. `std::string ownerOfFolder(const std::string &folder)`: walk `s_ownFiles`; among entries whose `folder` equals `folder`
   and for which `ps2xVoiceSetIs(character)` is true return the longest `character`; else "". (`folder` in players.txt looks like
   `player/b_nin`, without a leading slash; check how OwnFile stores it and match that.) Mind declaration order:
   `ps2xVoiceSetIs` lives outside the anonymous namespace.
3. `slotRequestHook(rdram, ctx, runtime)`: when `ctx->pc == kSlotRequestAddr`:
   - read slot address and wanted name; every guest address must be range checked against main memory (use the existing
     `saveRange` / `saveWord` helpers or the same pattern); on any failed check just call the original;
   - only if the directory string is exactly `/player` and the wanted name is not empty (bounded reads, 32 bytes);
   - `owner = ownerOfFolder("player/" + name)`; keep `static std::map<uint32_t, std::string>` slot address -> owner of the
     last request (guest thread only, say so in a comment);
   - if state is 2 or 3, the 32 name bytes are equal, an owner was remembered for this slot, and it differs from `owner`:
     zero the slot's 32 name bytes and log once per event
     `[player] morph '%s' reloaded: files of '%s' -> '%s'\n` (print "shared" for an empty owner);
   - remember `owner` for the slot.
   Then always call `s_origSlotRequest(rdram, ctx, runtime)` exactly like `itemMakeHook` does.
4. Install in `ps2xPlayerRegistryInstall`, right after `installSaveHooks(rt)` and only when `s_ownFiles` is not empty (after
   `registeredBodies()` was read), using `installSaveHook`-like code with the log `[player] morph owner check ok` or
   `[player] morph owner check not installed`. Env `PS2X_MORPH_OWNER=0` turns it off (log one line).
   It must not depend on the early `return` of the PS2X_LIFE_ITEM block.

## How to finish
Re-read your diff once. Your final message is the report: line ranges, anything unclear, then `STATUS: DONE` or `STATUS: BLOCKED - why`.
