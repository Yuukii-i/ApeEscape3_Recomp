# Task PM2: a new character gets its own body folder

Replaces the earlier PM1 idea (file swap behind Kei's name; already reverted). Tag code `// FEAT-PM2`.

## Ground truth
- The game asks for the player's body by name. `0x34A7FC` (no arguments) returns v0 = `0x742250`, a zero-padded
  32-byte name (`b_nrm` boy, `g_nrm` girl), and sets the byte `0x742240` to 1. It has two callers, both through
  PS2_DCALL (`0x4DE150` scene start, `0x4E6058`). It reads the main character word `0x649910` (0 boy, 1 girl).
- The caller loads every file of folder `/player/<name>`. If the slot already holds the same name nothing is
  loaded [log play_1224_0115: Kei -> Spike read no body file]. A different name frees the old body first.
- All these requests reach our file server by path: `VfiArchive` (`Kernel/Stubs/VfiArchive.h`, included only by
  RPC.cpp) via `find`, `findDir`, `enumerateDirectory`, `readFileData`. The real folder is `debug/us/player/b_nrm`
  (4 files). Files inside a new folder keep Kei's file names (`pl_b_nrm...`): the game looks those up by name.
- `ps2xGetVoiceSet()` (IsoDisc.cpp) gives the current set: `kei`, `spike_ps1`, `spike_ae2`, `jimmy`, or empty. At a
  character change it is already the new one when scene start runs.

## Files
1. NEW `src/lib/dev/player_registry.cpp` + its line in `ps2xRuntime/CMakeLists.txt` next to char_select.cpp.
2. `Kernel/Stubs/VfiArchive.h`. No other header may change. 3. `dev/dev_console.cpp`: only the install call.

## 1. player_registry.cpp
Reads `mods/players/players.txt` once (thread safe, first use). `#` starts a comment line. Lines:
- `body <character> <base name> <new name>`      e.g. `body spike b_nrm spike_nrm`
- `file <new name> <file in the folder> <path under mods/players> <size>`
Checks: names are 1..31 characters of [a-z0-9_]; no `..`, `\`, `:` or leading `/` in paths; size 1..16 MiB and equal
to the file length; new name differs from the base name; no duplicate new name. A body whose files are missing or bad
is dropped whole (never half a body). Every drop logs its reason. `PS2X_PLAYERMODEL=0` or no players.txt = nothing registered.
Use `ps2xSafeLog` with the prefix `[player]` (it reaches the play log; stderr does not).
API (declare with extern where used, as the project does for ps2xGetVoiceSet; define the struct identically, or
avoid sharing a struct by using plain parameters/callbacks; no new header):
- list of bodies: base name, new name, files {name, shared_ptr<const vector<uint8_t>>}, for VfiArchive.
- `std::string ps2xPlayerBody(const std::string &base)`: new name for the current voice set, or empty. A character
  matches when the set equals its id or starts with id + `_`.
- `void ps2xPlayerRegistryInstall(PS2Runtime &rt)`: wraps `0x34A7FC` with lookupFunction/replaceFunction.
Wrapper: when ctx->pc is the entry, main character word is 0, ps2xPlayerBody("b_nrm") is not empty AND the archive really has
that folder: write the 32-byte zero-padded name at 0x742250, byte 1 at 0x742240, v0 = 0x742250, ctx->pc = ra, return
without calling the original. In every other case (also a resume with pc inside the body) call the original.
Log `[player] body '<name>' for set '<set>'` when the answer differs from the last one, including back to `b_nrm`.

## 2. VfiArchive.h
- VfiEntry gets `std::shared_ptr<const std::vector<uint8_t>> hostData`.
- End of initialize(), before the self test: for each body find the base folder `debug/us/player/<base>` through
  m_dirsByPath. Add `debug/us/player/<new>` to m_dirsByPath with an unused relOff (from 0xFFFF down, not in m_dirs),
  and copies of the base folder's files with the new path, crc16 and dirRelOff; listed files get hostData and the
  new fileSize (startSector and isoLsn stay the original's). A listed file absent from the base folder: skip the
  body, log it. Do not add the folder to m_dirs (it must not show up when `player` itself is listed).
- readFileData: with hostData copy from memory with the same clamping. The `.sz` paths (size header in find(), compressed
  read in readFileData) must use hostData when present. Entries without hostData behave exactly as before.

## 3. dev_console.cpp
Call `ps2xPlayerRegistryInstall(rt)` next to `ps2xCharSelectInstall(rt)`.

## Rules
Read the code you touch first; match its style. DO NOT build, run the game, commit, or touch other files. No game data or
instruction words in code or comments. Report: files and line ranges, anything unclear, any risk you see.
