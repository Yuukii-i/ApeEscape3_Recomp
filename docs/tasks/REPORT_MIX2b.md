Task MIX2b

- tools/songmixer/src/song.rs:
  - Removed `RtTone::part` and added `RtTone::addr: u32` (the `.bd` sample byte address) so tests can verify part sample membership directly from `RtTone`.
  - Added `Song::tone_part: [Vec<Vec<Option<u8>>>; 16]` built once per channel in `Song::build` (keyed by channel `0..16`, program index, and tone index) and `Song::part_for(&self, ch0: usize, prog: u8, t_idx: usize) -> Option<u8>`.
- tools/songmixer/src/synth.rs:
  - Updated `Engine::note_on` to track each matched tone's `t_idx` and look up `part` via `song.part_for(ch, prog_no, t_idx).unwrap_or(0)` (plain slice indexing, no allocation/lock/hashing on the audio thread).
- tools/songmixer/src/main.rs:
  - In `App::ui_mixer`, removed `shared.clear_part_solos()` and per-part `set_part_solo` calls; instead built `part_mask: [[u64; 4]; 16]` and `mask: u32` first and stored each `shared.part_solo[c][w]` and `shared.solo` word once with its final value. Kept `clear_part_solos` in `open_mixer`.
- tools/songmixer/tests/songs.rs:
  - Adapted `every_song_parts_valid` to use `song.part_for(c, prog[c], t_idx)` instead of `RtTone::part` and to assert `ci.parts[part as usize].samples.contains(&t.addr)` for every channel of every song.
  - Added `s_20_christmas_shared_program_parts_and_solo` verifying channels 5 and 14 tone-to-part sample addresses and soloing part 0 of channel 5 (`|solo - (all - muted)| <= 1e-5` with limiter off).
- Doubt: Could not run `cargo test` or `cargo check` because terminal commands are disabled in this mode.

STATUS: DONE
