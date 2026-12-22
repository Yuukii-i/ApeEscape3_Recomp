Task MIX4

## Changes per file

### tools/songmixer/src/main.rs
- Replaced `i.raw_scroll_delta` with `i.zoom_delta()` for Ctrl+wheel / pinch zooming (`new_zoom = old_zoom * zoom_delta`) while preserving zoom-around-mouse-position and Shift+wheel / horizontal scrolling via `i.smooth_scroll_delta`.
- Wrapped `BarState::Filled` and `BarState::Original` `p.rect_filled(...)` arms in `draw_lane` with `{ ...; }` so all `match` arms evaluate to `()`.
- Replaced deprecated `ui.id()` calls with `ui.scope_id()` (4 call sites).
- Changed `App::saved` from `HashMap<String, String>` to `HashMap<String, MixFile>` and updated `refresh_saved` to keep the newest `MixFile` per `song` ID from `mix::scan`.
- Updated `ui_list` to classify songs via `mix::classify_song`, group them into `"To mix"`, `"Mixed"`, and `"Unnamed"` with dim headings and counts (hiding empty groups), sort each group with `mix::cmp_song_items` (natural order, case-insensitive), and match search queries against song ID, saved level name, and built-in known level name.
- Distinguished `"mix saved"` (for `SongGroup::Mixed`) from `"name saved"` (for `SongGroup::ToMix` with a saved file).

### tools/songmixer/src/mix.rs
- Updated `scan` to sort valid JSON files by modified time descending (newest first, path as tie-breaker) while skipping unreadable or invalid JSON files, so `find_for_song` returns the newest matching file.
- Added `SongGroup` (`ToMix`, `Mixed`, `Unnamed`), `is_mixed`, and pure `classify_song(song_id, saved)` implementing the naming and mixing rules.
- Added `nat_cmp` and `cmp_song_items` for case-insensitive natural number sorting by shown name then song ID.

### tools/songmixer/tests/songs.rs
- Added `classify_groups_and_order` testing all three groups, group ordering, named-only, renamed instruments only, channel volume, part volume, mute-only, fill-only, and saved name precedence over built-in names.
- Added `newest_file_wins_and_broken_json_skipped` testing modified-time selection and skipping broken JSON files in a temp directory.
- Added `natural_number_order_and_song_sort` testing case-insensitive natural number ordering (`boss2` before `boss10`).

## Doubts / Notes
- Not compiled or tested locally because terminal commands were disabled for this run.

STATUS: DONE
