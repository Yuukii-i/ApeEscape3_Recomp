# Task MIX4: compile fixes for MIX3, and Song Mixer list - show saved names, and sort named songs first

Implement this now. Rust crate tools/songmixer. Edit ONLY tools/songmixer/src/main.rs, mix.rs and tools/songmixer/tests/songs.rs. No new crates, no save format change.

## Tools
Use ONLY your file tools (read, list, search in files, edit, write). NEVER call the terminal or run any command, not even to search, check or build:
a command is denied in this mode and ends your whole run. DO NOT run the game, PCSX2 or the mixer. Do not build or commit (Claude does).
Do not touch mods/ (the user's real saved mixes).

## First: main.rs does not compile (egui 0.38.1). Fix these
1. ~line 818: InputState has no `raw_scroll_delta`. Also, egui turns Ctrl+wheel into zoom itself, so `smooth_scroll_delta` stays 0 while Ctrl is held: use
   `i.zoom_delta()` (method, f32 factor, 1.0 = none) for Ctrl+wheel: new_zoom = old_zoom * zoom_delta. Keep Shift+wheel / horizontal wheel for sideways
   scrolling with `i.smooth_scroll_delta()`. The rest of that block (zoom around the mouse position) stays.
2. ~line 1383-1393: match arms have different types, because `rect_filled` returns ShapeIdx. End those arms with `;` inside braces so every arm is ().
   Check the rest of main.rs for the same two mistakes: the compiler may have stopped before showing them all.
3. `Ui::id` is deprecated in this version: use `Ui::scope_id` where you use it. Only warnings, so change nothing else for it.

## Then
## What the user wants
They are naming songs first and mixing later. The song list must show the name they saved, and tell "only named" from "really mixed".

## Rules
- Match a saved file to a song by its `song` field, never by the file name. Several files for one song: use the newest one (modified time).
- Shown name of a song: the saved `level` if not empty, else the built-in known level, else none (then only the song id, dim, as now).
- Mixed = the saved file has any channel or part volume below 1.0, or any timeline edit (mute or fill). Renamed instruments alone are not a mix.
- Named = it has a shown name.
- Put this in one pure function in mix.rs (song id + saved file -> name, group) so it can be tested.

## List order
1. Named, not mixed. 2. Mixed. 3. Not named, not mixed. Small dim heading above each group with its count: "To mix", "Mixed", "Unnamed".
Hide empty groups. Inside a group sort by shown name, then song id, ignoring case, with numbers in natural order (boss2 before boss10).
Search matches the saved name, the built-in name and the song id. Keep the group order while searching.
Refresh the list after every save and when returning from a song, without restarting. An unreadable or broken file is skipped and must not hide the song.
Opening a song loads its saved file found by the same rule, with the saved name in the level field. Saving again updates that file. If the name was changed,
keep the current rename and overwrite protection.

## Tests
- The three groups and their order, including: named only, names of instruments changed only, channel volume changed, part volume changed, mute only, fill only.
- Saved name wins over the built-in one; newest of two files wins; a broken JSON is skipped; natural number order.
Keep all existing tests passing. Write only to a temp folder.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MIX4`, then what changed per file and any doubt, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MIX4 FINISHED ===` (or `=== TASK MIX4 BLOCKED ===`) on its own line.
