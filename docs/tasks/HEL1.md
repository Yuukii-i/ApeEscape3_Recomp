# HEL1: Helga as a playable character, step 1 (levels, saves, loading screen)

Implement this now. Tag `// FEAT-HEL1`. Files, all in `PS2Recomp/ps2xRuntime/src/lib/dev/`: `dev_console.cpp`,
`player_registry.cpp`, `loading_screen.cpp`. No header, no other file. DO NOT build, run the game or commit. Do not open
C:\reference. Match the style of the code around you; no AI attribution anywhere.

## Ground truth
- Helga stands in for Yumi: main character word 1, base body `g_nrm`, her own body `helga_nrm` (registered through
  mods/players/players.txt as `body helga g_nrm helga_nrm`; the registry already accepts any base).
- `ps2xPlayerBody(base)` picks a body by comparing the current voice set name with the body's character name.
- A voice set name without files (`mods/voices/helga` does not exist) just means the disc's own voices: that is what we want.
- Yumi's roster entry has an empty voice set = "leave the set alone". That must stay so after Spike or Jimmy, but after
  Helga the set must not stay `helga`, or Yumi would turn into Helga.

## Do
1. `dev_console.cpp`, `kWhoRoster`: append `{"helga", 1u, "helga"}` at the end.
2. Replace `whoNeedsVoiceSet` by a function that returns the set to switch to, empty = none: the entry's own set when it is not
   empty and differs from the current one; `"kei"` when the entry's set is empty and the current set is `"helga"`; else empty.
   Use it in all three places: the reload (`s_reloadWantSet`), `ps2xApplyWhoNow` (`ps2xSetVoiceSet` and `s_whoRoomSet`), and
   any other caller you find.
3. `kWhoNext` search: with mc 1 and set `helga` the current entry is Helga, with mc 1 and any other set it is Yumi.
4. `ps2xCurrentWho`: with mc 1 return `"helga"` when the set is `"helga"`, else `"yumi"`. With mc 0 and set `helga` it returns `kei`
   (already so by the fallthrough; keep it).
5. `player_registry.cpp`, `bodyNameHook`: also handle main character 1, with base `g_nrm`. Any other value: original. When
   no body of ours applies, call the original exactly as now. Keep the log line and `s_lastAnswer` (its default answer for a girl is
   `g_nrm`). Nothing may change for mc 0.
6. `kSaveWho`: append `"helga"` (id 6; never renumber). In the row picture code the ids 1, 2 AND 6 keep what the game set
   (today everything from 3 up gets step 2 or 3).
7. `saveFinishHook`: the check `(who == "yumi") != (mc == 1u)` must accept `helga` as a girl too.
8. `loading_screen.cpp`, `choose()`: when the hero is `helga` and `mods/loading/helga_none.lsp` exists, use `helga` in place of `yumi`.
   In the effect fallback, `helga` falls back to `mods/loading/yumi_<gadget>_fx.lsp`.
9. Search the three files and `char_select.cpp`, `select_room.cpp` for any other place where a name outside the known ones would do
   something wrong. Do not change those last two files: report what you find.

## Reply (12 lines at most)
Line ranges, deviations, what you found in point 9, risks.
