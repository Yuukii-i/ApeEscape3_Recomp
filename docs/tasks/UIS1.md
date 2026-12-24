# UIS1: looks of the user interface (Ape Escape 1 / Ape Escape 2)

Implement this now. Tag `// FEAT-UIS1`. File: `PS2Recomp/ps2xRuntime/src/lib/dev/player_registry.cpp` only. No headers, no build,
no run, no git changes, no AI attribution, no instruction words in comments. Do not open C:\reference.

`mods/players/players.txt` gets a new kind of line: `set <name> <line>`, where `<line>` is an ordinary `file ...` or `replace ...`
line. It counts only when `<name>` equals the chosen look: environment PS2X_UI_SET (`ae1`, `ae2`; empty, unset or `ae3` = none;
names follow validName's rules). Otherwise it is skipped silently.

1. An active `set` line is checked exactly like the plain line (same functions, same messages). It replaces the contents of a
   plain line for the same target (`file`: body + file name; `replace`: folder + file name) wherever that line stands in the
   list; with no plain line for the target it is simply added. Two active `set` lines for one target: the first wins, one log line.
2. If the file of an active `set` line is missing or has the wrong size, only that line is dropped (one log line) and the plain
   line, if any, stays in force. A bad `set` line must never drop a body or the other replacements. Look at how the existing code
   drops things and keep that behaviour for plain lines.
3. Log once: `[player] look 'ae1': N files` (N = active lines used). With an unknown name N is 0 and it is logged too.
4. With PS2X_UI_SET unset, behaviour and log stay as they are today.

Reply (8 lines at most): line ranges, deviations, risks. State plainly that nothing was built.
