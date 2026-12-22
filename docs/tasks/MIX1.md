# Task MIX1: Song Mixer, a small standalone program

## CHANGE (user, 2026-12-18): native Rust program instead of a web page. This section overrides "Form", "Audio" and "Verify" below.
- One Windows exe, crate in `tools/songmixer/` (own Cargo project, `target/` git-ignored, Cargo.lock kept). GUI: `eframe`/`egui`. Sound: `cpal`.
  JSON: `serde`/`serde_json`. File dialog, if needed: `rfd`. Add other crates only if really needed and list them in the report. No Python,
  Node, browser or local server at run time. Remove any web files already written.
- Port the archive reading from `tools/vfi/vfi.py` (read-only, seek and read just the needed files, never load the 2 GB file). Find the disc
  image the same way; if it is missing, ask with a file dialog and remember the path. Never write game data to disk.
- Responsive means: the window never freezes and the layout adapts. Load and decode on a worker thread (show "Loading..."). The audio
  callback owns the synth: no locks, allocation, file access or logging in it; talk to it through atomics and a lock-free queue; free old
  songs on another thread. Slider changes are audible within about 50 ms. Repaint only while playing or interacting (no 100 % CPU when
  idle). Rows stretch with the window, scroll when there are many, work from 700x450 up to full screen, and respect Windows scaling.
- Keep playing if the output device changes or disappears: reconnect, or say so. Support any device sample rate.
- Release profile: optimised, no console window, readable error box on a crash. Provide `Song Mixer.bat`, which builds once if the exe is
  missing (clear message if Rust is missing) and then starts it.
- Put the archive, MIDI, bank and synth code in a library module with tests (`cargo test`) that cover the "Verify" list, except
  the server points. Level names must not escape the mods/music_mix folder. Building only this crate with cargo is allowed.
- Style: dark, close to the sketch and FL Studio: flat panels, one accent blue, thick sliders with round handles, large media buttons.

Implement this now in `C:\ApeEscape3_Recomp\tools\songmixer\`. It is separate from the game: touch nothing outside that folder
except the report. Do not build or run the game, use PCSX2, commit, or install packages. You may run Python and Node to test.

## What the user wants
A very simple program to set, by ear, how loud each instrument of a level's song is while the player crouches. Pick a song, hear it,
drag one volume bar per instrument, save. The game will read the saved file later (not part of this task).
The user's sketch: dark window. Top bar: level/song name on the left, Play, Pause, Stop in the middle, a line under it. Below: one row
per instrument, name on the left, a long horizontal volume slider on the right. FL Studio feel. Keep it that simple.

## Form
- `songmixer.py`: Python 3 standard library only. Serves the page on 127.0.0.1 only (free port), opens the browser, and reads songs
  straight from the user's disc image through `tools/vfi/vfi.py` (reuse its functions; add `--iso`). Never write game data to disk.
  Reject requests whose Host header is not 127.0.0.1/localhost, and accept song names only from the known list.
  It exits when its console window is closed.
- `Song Mixer.bat`: double-click starter. If Python or the disc image is missing, show a clear message and wait for a key.
- `index.html`, `app.js`, `synth-worklet.js`: plain JS, no libraries, nothing loaded from the internet.

## Screens
1. Song list: every song, known level name first, then the song id; a search box; a mark on songs that already have a saved mix.
2. Mixer: the sketch. Also: a back button, the position and length, a loop that behaves like the game, a "Normal / Crouch" switch
   that fades between the original song and the mix over 0.4 s (how it will feel in game), and Save.
   Row: small activity light when the instrument plays, editable name, slider 0..100 % (default 100), the number, and Solo.
   Solo is only for listening and is never saved. Sliders act immediately while playing. Keyboard: Space = play/pause.
   Default names: "Drum kit" for kit programs, else "Instrument N (low|mid|high)" from the average note. Warn before leaving with
   unsaved changes. The level name in the top bar is editable.

## Save file
`mods/music_mix/<level name or song id, made filename-safe>.json`, written atomically:
`{"version":1,"song":"s_18_156bpm","level":"seaside_a","mixes":{"crouch":{"fadeMs":400,"channels":[{"channel":1,"name":"...","volume":0.35}]}}}`
channel = 1..16, volume = 0..1 (linear gain), every channel used by the song listed. Opening a song loads its saved mix, matched by
the "song" field. If the level name changes, rename the file instead of leaving two. Never overwrite another song's file; say so.

Known level names: s_18_156bpm=seaside_a, s_3_update=castle_a, s_31_update=tomo_a, b_1_white_brass=boss1_a, b_3_stage_a=boss2_a,
b_3_yellow_update=boss3_a, j_2_f=travel_a, s_30_stationa_lessbeat=Hub. Others: no name yet; the user can type one.

## Data (all under debug/us/sound/bgm/ in the archive; verified on all 62 banks, 3479 samples)
- `<song>.mid`: standard MIDI format 0, division from the header. Channel events matter: program change, note on/off, CC 7, 10, 11, 1,
  pitch bend. CC 99 value 20 = loop start, 30 = loop end (check this against the files: all 68 are there).
- `<song>.hd` + `<song>.bd`. Shared banks: b_3_stage_a/b -> b_3_stage; b_4_* -> b_4; j_2_f, j_3, j_4, j_9_retake ->
  s_30_stationa_lessbeat (j_9 is a guess). Find them by rule plus a small table, and report any song without a bank.
- `.hd`, little endian: u32 hdSize, u32 bdSize, u32 0, "SShd", u16 at 0x10 = P, the program table offset. At P: u16 maxIndex, then
  maxIndex+1 u16 program offsets relative to P (0xFFFF = none).
- Program, 8 bytes: [0] = 0xFF: drum kit, else (b & 0x7F)+1 tones; [1] volume; [2] pan (0x40 centre); [5] 0x7F; [6],[7] = first and last
  note of a kit (one tone per note, count = last-first+1). Then 16-byte tones.
- Tone: [0] lowest note, [1] highest note (kits: other meaning, ignore), [2] root note, [3] signed fine, u16[4] sample address / 8 in
  the .bd, u16[6] ADSR1, u16[8] ADSR2, [11] volume, [12] pan, [13] probably pitch bend range in semitones, [15] flags (unknown; 128 likely
  reverb). Address 0xFFFF = empty tone. Every tone whose range contains the note sounds (layers).
- Samples: PS ADPCM, 16-byte blocks, flags in byte 1: 1 = end, 2 = repeat, 4 = loop start.
- Pitch (verified by measuring samples): playback rate = 44100 * 2^((note - root + fine/16) / 12). For kits use the same formula (not
  verified).
- Volume: product of velocity, program, tone, CC 7 and CC 11, each /127. ADSR: follow PS2Recomp/ps2xIOP/src/spu2/spu2_mixer.cpp. No reverb.

## Audio
Sequencer and synth run live in an AudioWorklet (pre-rendering 16 stereo tracks would take too much memory). Decode each sample once.
Per channel: smoothed gain (about 20 ms), solo, activity level. 48-voice limit; drop the quietest. Master limiter so it cannot clip
harshly. Stop resets to the start; pause holds. No clicks on loop, pause or stop.

## Verify before reporting (no need to listen)
- Parse every song in Node or Python with the same code the page uses: no errors, every note finds a tone (report the misses per song).
- Offline render of 10 s of 3 songs: not silent, no NaN, peak sane; setting a channel to 0 removes exactly that channel.
- Server: list, load, save, reload, rename, bad song name, path traversal in the level name, foreign Host header.
- Delete test output and any test files in mods/music_mix.

## Report
docs/tasks/REPORT_MIX1.md (max 40 lines): what works, test results, what is a guess. First line `Task MIX1`, last line `STATUS: DONE`
or `STATUS: BLOCKED - <why>`.
