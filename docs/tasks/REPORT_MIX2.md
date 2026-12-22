Task MIX2

Changes per file:
- tools/songmixer/src/song.rs: Added `MAX_PARTS` (256), `PartInfo`, `note_name`, `format_note_range`, `RtTone::part`, and `ChannelInfo::parts`. In `Song::build`, tracked per-channel hit tones, grouped them into parts by shared sample address and mirrored stereo pairs (`a.pan + b.pan` within 2 of 128, `pan != 64`), excluded unhit tones, sorted by `(lo, samples[0])`, checked the `MAX_PARTS` bound, assigned `RtTone::part`, and generated default names ("Note C4", "C3 to E4", with " (1)"/" (2)" suffixes for duplicates).
- tools/songmixer/src/synth.rs: Added `part_vol`, `part_solo`, and `part_activity` (plus helpers) to `Shared` using fixed-size atomics. Stored `part: u8` on `Voice` at `note_on`. Updated `Engine::render` to compute smoothed per-(channel, part) gain (`channel * part` in Crouch mode, 1.0 in Normal mode with the 0.4 s fade), handle both channel and part solos, and track per-part activity levels.
- tools/songmixer/src/mix.rs: Added `PartMix` and `ChanMix::parts` (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). Updated `mix::save` to reject NaN volumes and clamp/round both channel and part volumes to `0.0..=1.0`.
- tools/songmixer/src/widgets.rs: Widened `widgets::slider` `id` parameter from `u8` to `u32`.
- tools/songmixer/src/main.rs: Added `PartRow` and expandable `Row` state, "Open all / Close all" button in the top bar, expand/collapse arrow for 2+ part rows, "split" mark on closed rows with non-1.0 part volumes, indented part rows (activity light, editable name, dim note range, unique-id slider, % drag value, Solo), version 2 save/load with sample-address part matching, and `Mixer::snapshot` tracking part names and volumes.
- tools/songmixer/tests/songs.rs: Updated `sample_file` for `ChanMix::parts` and added tests `s_18_156bpm_parts`, `every_song_parts_valid`, `part_muting_and_solo_exact`, `normal_mode_ignores_part_volumes`, and `mix_v1_load_and_v2_roundtrip`.

Doubt / notes:
- Not compiled or run (file-tools-only mode, no terminal commands executed).
- If two different channels in a song ever share the exact same `RtProgram` and hit different subsets of tones, `RtTone::part` is a single `u8` per tone in `Song::programs`.

STATUS: DONE
