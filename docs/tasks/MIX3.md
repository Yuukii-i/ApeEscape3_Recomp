# Task MIX3: Song Mixer timeline - mute an instrument in some sections, and keep it playing where the song drops it

Implement this now. Rust crate tools/songmixer (egui/eframe). Edit ONLY tools/songmixer/src/*.rs (a new file arrange.rs is fine) and
tools/songmixer/tests/songs.rs. No new crates.

## Tools
Use ONLY your file tools (read, list, search in files, edit, write). NEVER call the terminal or run any command, not even to search, check or build:
a command is denied in this mode and ends your whole run. DO NOT run the game, PCSX2 or the mixer. Do not build or commit (Claude does).
Do not touch mods/ (the user's real saved mixes).

## Facts (measured on all 68 songs)
480 ticks per quarter, MIDI format 0. Most songs start with ONE short 1/8 (or 1/16) pickup bar, then 4/4 (some 3/4, 5/4 or a 2/4 bar inside), so the bar grid
must come from the time signature meta events (FF 58), never from a fixed length. Up to about 121 bars; typical 66. Tempo can change (up to 15 tempo events).
The loop markers sit about 20 ticks before a barline. 9% of notes are played slightly before their barline.

## Bar grid (song.rs, built once in Song::build)
bars: Vec<{tick_start, tick_end, time_start, time_end}>. A note-on at most 40 ticks before a barline belongs to the NEXT bar (call this rule `bar_of_note`).
Per (channel, part) and bar: number of note-ons. This drives the timeline.

## Arrangement (new arrange.rs)
Per (channel, part), one state per bar: Original, Muted or Filled, plus a pattern {first_bar, bar_count 1|2|4}.
- Muted: notes that belong to a muted bar are not heard, and a note still sounding from an earlier bar fades out (20 ms) at the barline.
- Filled: the part plays its pattern in that bar. Only bars where the part has no note-on can be filled. Pattern notes keep their offset from the bar
  start (early notes keep a negative offset), velocity, length and program. Consecutive filled bars step through the pattern's bars in order. A note
  is dropped if its offset is past the end of a shorter target bar; a note-off is never lost (clamp it to the song end).
- Default pattern: the part's most common non-empty bar (compare notes and offsets rounded to 10 ticks); tie -> more notes, then earlier. Length 1.
Build on the UI thread an immutable Arc<Arrangement> with muted bars and a time-sorted list of fill note-on/off events (ticks converted through the
tempo map). Send it to the audio thread through the same lock-free ring style as the song and return the old one to be freed off the audio thread.
No allocation, lock or free on the audio thread.

## Sound (synth.rs)
- All of this applies to Crouch mode only; Normal mode must sound exactly like the untouched song, with the same 0.4 s fade between them. So a voice
  carries a flag: original, original-but-muted (heard only in Normal) or fill (heard only in Crouch). Gains combine with channel volume, part volume and Solo.
- A fill note-on starts only the tones of that part; a fill note-off must not release original voices, nor the reverse.
- Seek, stop, pause, loop wrap and changing the arrangement during playback leave no stuck notes and cause no click.
- If voices run out, drop silent voices (muted in the current mode) first. Raise MAX_VOICES to 96.

## Screen (main.rs, widgets.rs)
- Under the transport: a "Sections" switch (off = today's view). On: every instrument row and open part row gets a timeline lane under its controls,
  all lanes aligned, plus one ruler on top with bar numbers, loop start/end marks and the playhead. Clicking the ruler moves playback there.
- Cell size selector: 1, 2, 4 or 8 bars (default 4). The lane spans the whole song; add horizontal zoom (Ctrl+wheel and - / + buttons) with one
  shared scroll for all lanes. At zoom 1 the whole song fits the width.
- Cell colours: plays = blue (stronger with more notes), muted = dark red outline with no fill, filled = green, silent = dark.
- Left click on a playing cell mutes it, again restores it. Left click on a silent cell fills it, again clears it. Dragging paints the same action across
  cells. A cell with several bars changes only the bars the action fits (muting the ones that play, filling the silent ones).
- Right click a playing cell: "Use as pattern: 1 bar / 2 bars / 4 bars". The pattern bars get a small dot.
- Row buttons: "Fill all gaps" and "Reset". On an instrument row every action applies to all its parts; a part with no notes at all cannot be filled.
- One short hint line: "Click a blue section to mute it. Click a dark section to keep the instrument playing there."
- Undo / Redo for timeline edits (Ctrl+Z / Ctrl+Y, at least 50 steps). A text field with focus keeps its own Ctrl+Z.
- Must stay usable at 700x450, with every row open, and repaint only while playing or interacting. Unsaved-changes detection includes the timeline.

## File (mix.rs), version 3
PartMix gains, skipped when empty: "mute":[{"startTick","endTick"}], "fill":[{"startTick","endTick"}] (adjacent bars merged) and
"pattern":{"startTick","endTick"} (only when fill is present; write the default one too). Channels with ONE part now also write `parts` when that part has
timeline edits. Loading: ranges map to bars by tick; ignore ranges that match no bar. Versions 1 and 2 load exactly as today with no edits.

## Tests (tests/songs.rs)
- Every song: bars are contiguous, cover every note, and per-bar note counts add up to the part's hits.
- Mute all bars of a part == part volume 0 (|diff| <= 1e-4, limiter off). Muting one bar changes nothing before that bar.
- Fill: for s_18_156bpm channel 1, the part with address 0x59c30 (hi-hat), fill all gaps: every bar that was empty now has sound from that part; bars that
  already played are unchanged; no note stays on after 3 loop wraps.
- Normal mode output with any arrangement is identical to no arrangement (<= 1e-5).
- Version 3 survives save and load; version 1 and 2 texts still load. Keep all existing tests passing.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MIX3`, then what changed per file and any doubt, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MIX3 FINISHED ===` (or `=== TASK MIX3 BLOCKED ===`) on its own line.
