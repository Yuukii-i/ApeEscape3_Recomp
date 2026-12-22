Task MIX1
Native Rust program in tools/songmixer/ (crate "songmixer"). Exe: tools/songmixer/target/release/songmixer.exe (15.1 MB). Start: double-click `Song Mixer.bat` (builds once if the exe is missing).
Crates: eframe/egui 0.38, cpal 0.18, serde, serde_json, rfd 0.18, rtrb 0.4 (lock-free queue). Nothing else. No web files, no Python/Node at run time.

## What works
- Library (src/): vfi.rs (port of vfi.py, reads only the 129 KB index + the needed files by seek), midi.rs, bank.rs (.hd + PS ADPCM), song.rs, synth.rs (sequencer + sampler, ADSR ported from spu2_mixer.cpp, 48 voices, limiter), mix.rs (save/load/rename, level names), audio.rs (cpal), widgets.rs.
- Window: song list (level name first, then id, search, "mix saved" mark); mixer screen like the sketch: back, level name (editable), Play/Pause/Stop, Normal/Crouch switch (0.4 s fade), Save, position bar (click to seek), per-row light + name + thick slider + % box + Solo; Space = play/pause; unsaved-changes prompt on back and on closing the window.
- Loading/decoding on a worker thread ("Loading..."). Audio callback has no locks/allocation/IO; atomics + rtrb queues; old songs are handed back and freed on the window thread. Repaints 30 fps only while playing, 1/s idle (idle CPU measured 0 s in 3 s). Device lost -> reconnect attempt every 1 s, position restored.
- Disc image: PS2X_ISO, saved path (%APPDATA%\SongMixer\disc.txt), repo build\PS2Recomp\ps2xRuntime\ApeEscape3.iso, else a file dialog. Saves to <repo>\mods\music_mix\<name>.json (atomic tmp+rename; name is [A-Za-z0-9_-] only; never overwrites another song's file; rename removes the old file).

## Tests (cargo test --release, 7 pass, all use the real library and the real disc)
- 68 songs parse, 0 errors, every song has a bank (no song without a bank). 140716 notes, 225 find no tone (0.16 %), in 10 songs (worst: s_08_hallowin 105, b_3_yellow_update 67, m_2_uranai 19, s_23 13, b_1_or 9, rest <=4).
- CC99 values in all files are only 20 and 30. 4 songs have no loop markers (p_3_majin_disco, p_4_majin_blues, p_5_majin_waltz, p_6_majin_cheek).
- Offline render 10 s of s_18_156bpm, s_3_update, b_1_white_brass: not silent (rms 0.26-0.28), no NaN. Setting a channel to 0: |all - muted - alone| <= 3.6e-7 for every channel (exact removal).
- Whole loop of all 68 songs: no NaN, peak <= 1.0 with the limiter, <= 48 voices, all 573 used channels audible at some point.
- Normal mode = original song regardless of sliders (diff < 1e-6). Pause: silent, holds position, largest sample step during the ramp 0.039. Stop resets to 0. Loop keeps position inside the loop.
- Save/load/reload, rename (old file removed), another song cannot take a file name, "..\..\evil" stays inside the folder, reserved names handled.
- Exe started 7 s: no crash, responding, 213 MB working set, 0 CPU idle, no sound played, closed by process id. Test files deleted (mods/music_mix not created).

## Guesses / not verified by ear
- Loop: jump from CC99=30 to CC99=20 forever; songs without markers loop from start to last event. No loop counts exist in the data.
- Default channel volume CC7=100, CC11=127, pan CC10=64 until the MIDI sets them. Pan = CC10 + (program pan-64) + (tone pan-64), equal power.
- Pitch bend range = tone byte 13 (2 semitones if 0). Kits use the same pitch formula. Sustain pedal (CC64) and all-notes-off handled.
- Master gain 0.5 then limiter; level versus the game not matched. Linear interpolation (the SPU uses Gaussian). No reverb.
- "Instrument N": N = MIDI channel number. Drum kit if most notes of the channel are in a kit program.
- No mixed program changes per channel are split: a channel is one row even if its program changes.
- UI never looked at by a human or screenshot; layout at 700x450 unchecked visually. 3 deprecation warnings from egui 0.38 remain.
STATUS: DONE
