# HEL3: own files per character; remove the hair speed limit

Implement this now. Tag `// FEAT-HEL3`. Files: `PS2Recomp/ps2xRuntime/src/lib/dev/player_registry.cpp` and
`PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/VfiArchive.h` (included by RPC.cpp alone; no other header may change). DO NOT build, run
the game or commit. Do not open C:\reference. No AI attribution.

## 1. Remove HEL2 completely
Delete everything tagged FEAT-HEL2 from player_registry.cpp (hook on 0x33B374, `[hair]` logs, PS2X_HAIR_*), plus the includes only it
needed. The hair was wrong in the briefing for another reason (a recorded animation), and the limit damped the swing in levels.
Keep everything tagged FEAT-HEL1.

## 2. New line in mods/players/players.txt
`own <character> <folder> <file> <path under mods/players> <size>`, e.g. `own helga etc/norma norma.pck.sz helga/norma.pck.sz 99999`
= while that character is chosen, the game file `debug/us/<folder>/<file>` has these contents; for everybody else it stays as it is
(the disc's, or a `replace` line's).
- Parse and check it like `replace` (same path, name and size checks, same error log); character through `validName`.
- "Chosen" = the rule in `ps2xPlayerBody`: voice set equal to the character's name, or starting with the name plus `_`.
- Registry offers a visit function like `ps2xPlayerReplacementsVisit`, with the character as an extra argument, and
  `bool ps2xVoiceSetIs(const std::string &character)` for the rule (use it in `ps2xPlayerBody` too).

## 3. VfiArchive.h
- At the end of initialize(), after the replacements: for each own file whose game path exists, keep a full copy of the existing entry with
  `hostData` and `fileSize` of the character's file, in a separate container keyed by path. Entry addresses must stay valid afterwards
  (pointers to entries are handed out).
- Every lookup by path (`find` and the places that read `m_filesByPath` for the `.sz` / no-`.sz` fallbacks) must use the chosen character's
  entry when there is one. Also the lookup by name or sector and the directory listings, if they can return this file: at least the SIZE
  they report must match what a read returns. Look at how `hostData` is served in all of them; say in the report which ones you covered.
- A file already opened keeps serving the contents it was opened with, if handles keep an entry pointer or copy.
- If anything caches unpacked contents by path, the cache must not mix characters.
- Log `[player] own file '%s' for '%s' ready` once at start, and `[player] own file '%s' used for '%s'` when a lookup answers with it, only when
  the answer for that path changes. No per-read logging. No cost for paths without own files beyond one hash lookup or an empty check.

## Reply (12 lines at most)
Line ranges, lookups covered, deviations, risks.
