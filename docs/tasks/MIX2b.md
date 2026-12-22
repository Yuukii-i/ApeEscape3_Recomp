# Task MIX2b: Song Mixer, two small fixes after MIX2

Implement this now. Edit ONLY tools/songmixer/src/song.rs, synth.rs, main.rs and tools/songmixer/tests/songs.rs. No new crates, no save format change.

## Tools
Use ONLY your file tools (read, list, search in files, edit, write). NEVER call the terminal or run any command, not even to search, check or build:
a command is denied in this mode and ends your whole run. DO NOT run the game, PCSX2 or the mixer. Do not build or commit (Claude does). Do not touch mods/.

## Fix 1: part index must be per channel
RtTone::part is one value per tone in Song::programs, but parts are numbered per channel. In s_20_christmas, channels 5 and 14 use the same
program 4, so the channel processed last overwrites the index of the other. Remove RtTone::part. Store the tone-to-part lookup per channel
(built once in Song::build, e.g. in ChannelInfo or a [channel] table keyed by program and tone index) and read it in Engine::note_on.
No allocation, lock or hashing on the audio thread: use a plain array or Vec lookup.

## Fix 2: no moment without solo
main.rs (end of ui_mixer) runs every frame: clear_part_solos(), then sets each part solo again. The audio thread can read between the two and
briefly hear everything. Build the full solo words first and store each AtomicU32/U64 word once with its final value, only writing what the words
must be (words of unused parts become 0). Keep clear_part_solos for opening a song.

## Tests (tests/songs.rs)
- s_20_christmas: for channels 5 and 14, every tone hit maps to a part of that channel whose `samples` contains that tone's sample address.
  Check the same for every channel of every song.
- Soloing one part of channel 5 in s_20_christmas gives only that part: |solo output - (all - that part muted)| <= 1e-5 with the limiter off.
Keep all 12 existing tests; adapt them where they read RtTone::part.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MIX2b`, then what changed per file and any doubt, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MIX2b FINISHED ===` (or `=== TASK MIX2b BLOCKED ===`) on its own line.
