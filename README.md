# Ape Escape 3 (SCUS_975.01) Static Recompilation

A static recompilation of the PlayStation 2 game **Ape Escape 3** (NTSC-U, `SCUS_975.01`) for modern PCs, built on a fork of [PS2Recomp](https://github.com/ran-j/PS2Recomp).

The game's MIPS R5900 (Emotion Engine) executable is translated ahead of time into native C++ (`recomp_source/`). A custom runtime provides the rest of the console: kernel and scheduler, GIF/GS/VU/VIF/IPU/DMA hardware, and high-level emulation of the IOP services the game talks to (file streaming, memory card, controller, sound).

> ## Current state: the game runs, expect bugs
> The game runs correctly from boot into its levels, with graphics, sound, controllers and saving. **In theory it can be beaten**, but a full start-to-finish playthrough has not been confirmed. Crashes and other problems are still possible.
>
> **There is no packaged release yet.** `main` is for people who want to build the game themselves. A launcher that does the build for you is planned before the next release.

You need your own legally obtained disc image of the game. **No game disc, executable or assets are included in this repository**, and none should ever be committed.

---

## What works

- Boot screens, opening movies, title menu, character select, levels, cutscenes and the hub.
- Saving and loading. Saves are stored in the `mc0/` folder.
- Sound: music, effects, voices and movie audio, played by the game's own sound driver.
- A Vulkan renderer with an SDL3 window, widescreen display with the HUD repositioned (menus stay 4:3), MSAA and render scale.
- Keyboard and game controllers, with controller selection in the settings panel.

## Known issues

- **Stability**: crashes can still happen.
- **Performance**: mostly 60 fps on the test laptop (Ryzen 7 7435HS), with dips and stutters in heavy scenes.
- **Audio**: reverb is not emulated.
- Graphical glitches may appear, especially in widescreen.
- Only Windows is supported.

---

## Building

Requirements: Windows, Visual Studio with the C++ tools (the author uses Visual Studio 2026), CMake, Ninja (included with Visual Studio), Python 3, the [Vulkan SDK](https://vulkan.lunarg.com/), and an internet connection for the first configure (it downloads dependencies such as SDL3).

**These steps have not yet been verified on a fresh copy.** If something fails, please open an issue.

```
git clone --recurse-submodules https://github.com/Yuukii-i/ApeEscape3_Recomp.git
cd ApeEscape3_Recomp
```

The recompiled game code is **not** in this repository. Generate it from your own copy of the executable:

1. Generate `recomp_source/` from `SCUS_975.01` with the recompiler ([docs/REGEN.md](docs/REGEN.md)).
2. Apply the patch scripts to `recomp_source/` (all are safe to run again):
   `tools/fix_vu0_flags.py`, `tools/fix_sqrt_s.py`, `tools/fix_vu0_q.py`, `tools/fix_vu0_r.py`, `tools/fix_delay_slots.py`, `tools/fix_branch_s64.py` (without it the music never plays).
3. Run `tools/fix_hidden_entries.py` **twice, in this order**:
   - first with no options (finds functions the splitter hid; without it the hub Data Desk freezes, among other things);
   - then `tools/fix_hidden_entries.py --addrs tools/hidden_entries.txt --split-returns` (without it entering water and un-morphing crash).

   `--addrs` turns the scan off, so the second command does not replace the first.

Then build, from an **x64 Native Tools Command Prompt**:

```
cmake -B build -G Ninja -DCMAKE_BUILD_TYPE=Release -DPS2X_ENABLE_AGRESSIVE_LOGS=OFF
cmake --build build
```

A full build of the generated code takes hours. Use a Release build; Debug builds are far too slow to play.

## Running

Put your disc image in the repository folder as `ApeEscape3.iso` (or set `PS2X_ISO` to its path), with `SCUS_975.01` next to it.

Create a file called `ps2x.ini` in the same folder:

```ini
[graphics]
renderer = new
aspect = fill
window = 1600x900
msaa = 4
vsync = on
```

Then start the game from PowerShell:

```powershell
$env:PS2X_FRONTEND='sdl'; $env:PS2X_SDL_RD='1'; $env:PS2X_GS_VULKAN='1'
$env:PS2X_GS_ASYNC='1'; $env:PS2X_VIF1_ASYNC='1'; $env:PS2X_EEDC='1'
.\build\PS2Recomp\ps2xRuntime\ps2EntryRunner.exe SCUS_975.01
```

## Controls

Press **F1** for settings (display, controllers, debug information) and **F11** for fullscreen. In the **Controllers** tab you can leave the choice on Auto, pick one controller, or use the keyboard only. The keyboard always works.

| PS2 | Keyboard |
| :--- | :--- |
| Left stick | W A S D |
| Right stick | I J K L |
| D-pad | Arrow keys |
| Cross / Circle | X or Space / C or Esc |
| Square / Triangle | Z / V |
| L1 / R1 | Q / E |
| L2 / R2 | Left Shift / Right Shift |
| Start / Select | Enter / Tab |

## Useful switches (environment variables)

| Variable | Effect |
| :--- | :--- |
| `PS2X_ISO` | Path to the game disc image. |
| `PS2X_ASPECT` | Display aspect (`16:9`, `16:10`, `4:3`, `fill`). |
| `PS2X_SG2_LLE=0` | Turn audio off. |
| `PS2X_AUDIO_WAV=<file>` | Record the audio output to a WAV file. |
| `PS2X_PERFHUD=1` | Show the performance overlay. |

---

## Branches

- `main`: the latest working state of the game.
- `develop`: work in progress, including experimental graphics features that are not finished.

## Repository layout

- `PS2Recomp/` : the recompiler and runtime (fork of PS2Recomp), included as a submodule.
- `recomp_source/` : generated game code (not in the repository, generate it locally).
- `docs/` : specs and findings. Reference behaviour is in `golden_pcsx2.md`, hypotheses in `HYPOTHESES.md`.
- `tools/` : VFI archive tool, patch scripts for the generated code, build and analysis scripts.
- `config.toml` : recompiler configuration (derived from the game; kept locally, not in the repository).
- `NOTES.md` : verified system facts, memory maps and protocol layouts.

---

## Development approach

This is a reverse-engineering project done by one person with heavy help from AI coding assistants, using [PCSX2](https://pcsx2.net) as the reference for how the real game behaves.

## Credits and legal

- [PS2Recomp](https://github.com/ran-j/PS2Recomp) by ran-j and contributors, the base recompiler and runtime.
- [PCSX2](https://pcsx2.net), the reference emulator used throughout.
- Ape Escape 3 is the property of Sony Interactive Entertainment. This project is unaffiliated. The repository includes no game disc, executable or assets. It does include some code derived from the game's graphics routines (translated vector unit programs and hand-translated graphics functions) in the `PS2Recomp` submodule.
