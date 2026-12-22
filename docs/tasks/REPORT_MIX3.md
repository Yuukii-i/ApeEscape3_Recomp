Task MIX3

Changes per file:
- tools/songmixer/src/lib.rs: Exposed `pub mod arrange`.
- tools/songmixer/src/midi.rs: Added `tick` to `Ev`, parsed `0xFF 0x58` time signature meta events into `time_sigs`, stored `tempo_segs`, `end_tick`, `loop_start_tick`, `loop_end_tick` on `Midi`, and added `Midi::tick_to_time` and `Midi::time_to_tick`.
- tools/songmixer/src/song.rs: Added `Bar` (`tick_start`, `tick_end`, `time_start`, `time_end`), `Song::bars`, `PartInfo::bar_hits`, `Song::bar_of_note` (40-tick early-note rule), and `Song::bar_at_time`; built contiguous bar grid and per-part bar hit counts in `Song::build`.
- tools/songmixer/src/arrange.rs: New module implementing `BarState`, `Pattern`, `SongNotes::extract` (note pairing and default pattern detection), `PartArrange`, `FillEvent`, and immutable `Arrangement::build` (muted bar lookup and time-sorted fill note-on/off events).
- tools/songmixer/src/synth.rs: Raised `MAX_VOICES` to 96, added `VoiceKind` (`Original`, `OriginalMuted`, `Fill`) and 20 ms barline fade-out (`mute_ramp`), added `Engine::set_arrangement`, isolated fill vs. original note-on/off handling, barline crossing detection, loop/seek/arrangement-swap handling without stuck notes, and silent-first voice stealing.
- tools/songmixer/src/mix.rs: Added `TickRange` (`startTick`, `endTick`) and optional `mute`, `fill`, `pattern` fields on `PartMix` with `serde(default, skip_serializing_if = ...)` for version 3 compatibility alongside v1/v2.
- tools/songmixer/src/audio.rs: Added lock-free `rtrb` ring buffers (`to_arr`, `from_arr`) and `Audio::send_arrangement` to swap `Arc<Arrangement>` onto the audio thread and free old ones on the UI thread.
- tools/songmixer/src/widgets.rs: Added timeline cell and loop marker color constants.
- tools/songmixer/src/main.rs: Added `Sections` toggle, cell size selector (1/2/4/8 bars), zoom (`-/+` and `Ctrl+wheel`), shared horizontal scroll and scrollbar, top bar ruler (bar numbers, loop markers, playhead, click-to-seek), aligned timeline lanes under instrument and open part rows, left-click/drag mute/unmute/fill/clear, right-click pattern menu (`1/2/4 bars`) with pattern dots, `Fill all gaps` and `Reset` row buttons, hint line, Ctrl+Z/Ctrl+Y undo/redo (respecting focused text fields), dirty tracking for timeline edits, v3 save/load (including 1-part channels with timeline edits), and repaint only while playing or interacting.
- tools/songmixer/tests/songs.rs: Updated `PartMix` literals in `mix_v1_load_and_v2_roundtrip` and added tests for bar grid contiguity/hit sums, bar muting vs. part volume 0 and pre-bar preservation, hi-hat gap filling and 3-loop-wrap voice cleanup, Normal-mode arrangement invariance, and v3 save/load roundtrip.

Doubts / unverified:
- Terminal commands are disabled in this mode, so `cargo check` / `cargo test` was not executed; compilation and test execution remain to be verified by the caller.

STATUS: DONE
