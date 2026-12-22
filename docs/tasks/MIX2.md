# Task MIX2: Song Mixer, split each instrument into its separate recordings

Implement this now. Rust crate: tools/songmixer (egui/eframe). Edit ONLY tools/songmixer/src/*.rs and tools/songmixer/tests/songs.rs. Add no crates.
DO NOT run the game, PCSX2 or the mixer. Do not build or commit (Claude does). Do not touch mods/ (it holds the user's real saved mix).

## Tools
Use ONLY your file tools (read file, list folder, search in files, edit or write file). NEVER call the terminal or run any command, not even to
search, check, format or build: a command is denied in this mode and ends your whole run with nothing saved. Edit the files as you go.

## Why
A row is one MIDI channel, but most channels play several recordings (tones). The user wants a volume for each one
(hi-hat without kick, one layer of an instrument without the other). Known facts: 573 channels; 467 of them have 2 or more parts.

## Parts (song.rs, built once in Song::build)
A part is a group of tones in the channel's program that share one volume:
1. Tones with the same sample address are one part.
2. A stereo pair is one part: same low, high and root note, and pans mirrored around 64 (a.pan + b.pan within 2 of 128, a.pan != 64).
3. Leave out tones that no note in the song ever hits.
Order parts by lowest note played, then by lowest sample address. Store per part: sample byte addresses (sorted), lowest and highest
note actually played, hit count. Give each RtTone its part index (u8 is enough; check the maximum and return an Err if it is ever exceeded).
Default name: single note -> "Note C4"; range -> "C3 to E4"; if two parts of a channel get the same name, append " (1)", " (2)".
Use MIDI 60 = C4.

## Sound (synth.rs)
- Shared gets a lock-free volume per (channel, part), AtomicU32 f32 bits like the channel volumes. Fixed-size, default 1.0. No allocation or
  lock on the audio thread. Voice stores its part index at note_on.
- Crouch mode: voice gain = channel volume * part volume, smoothed like the channel volume so moving a bar does not click.
  Normal mode ignores both, with the same 0.4 s fade as now.
- Solo must also work on a part: only that part is heard. A channel solo and part solos follow the current solo rules; any solo active
  silences everything not soloed. Solo is not saved.
- Add an activity value per part for the light, same method as the channel light.

## Screen (main.rs, widgets.rs)
- A row with 2 or more parts gets a small arrow at its left. Clicking it opens indented, slightly shorter part rows below: activity light,
  editable name, note range in dim text, volume bar with %, Solo. Rows with 1 part have no arrow, but keep names aligned.
- One "Open all / Close all" button near the save button. Rows start closed, except rows with a part volume below 1.0, which start open.
- The channel bar stays the master of its parts. Show a small "split" mark on a closed row if any part volume is not 1.0.
- The list must scroll and stay usable at 700x450 and with 16 channels open. Widget ids must be unique per (channel, part): widgets::slider
  now takes a u8 id, so widen it.
- Unsaved-changes detection (Mixer::snapshot) must include part names and volumes.

## File (mix.rs)
version 2. ChanMix gains `parts` (serde default = empty, skipped when empty): [{ "samples":[addr,...], "low":60, "high":61, "name":"Kick", "volume":0.5 }].
Write `parts` only for channels with 2 or more parts. Loading: match parts by equal `samples`; unknown or missing parts keep the default, volume 1.0.
Version 1 files must load with the same channel names and volumes as today and all parts at 1.0. Clamp volumes to 0..1; reject NaN.

## Tests (tests/songs.rs, same style and disc lookup as the existing ones; write only to a temp folder)
- s_18_156bpm parts per channel 1..10 are at most 6,2,2,5,2,6,3,1,2,1 (fewer only if a tone is never hit); channel 1 has one part holding address 0x6aff0.
- Every song: every tone that is hit has a valid part index, and the hit counts are above 0.
- Muting one part: |all - muted - that part alone| <= 1e-5 over 10 s of channel 1 of s_18_156bpm, below the limiter.
- Normal mode output is identical whatever the part volumes are.
- A version 1 JSON text loads; version 2 survives save and load unchanged.
Keep the existing tests passing.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MIX2`, then what changed per file and any doubt, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MIX2 FINISHED ===` (or `=== TASK MIX2 BLOCKED ===`) on its own line.
