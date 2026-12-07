# F1 panel cleanup and controller selection: design

Date: 2026-12-07. Approved by the repo owner.

## Intent
Make the F1 panel usable, and let the player choose which controller plays (a GitHub report: a keyboard's virtual
Xbox pad took slot 0, so a DualSense was never read).

## Approaches
- Controllers: take the reporter's raylib patch (lightly tested, raylib only) or build our own on SDL. **Chosen: own,
  SDL only** (planned feature; SDL carries to Linux and Android).
- Panel: keep the inherited debugger tabs hidden, or delete them. **Chosen: delete the unused ones** (git history keeps them).

## Panel layout (T116)
Tabs: **Display** (render scale, fullscreen, enhanced, save settings), **Controllers**, **Graphics tools** (existing
editors under headings: Lights & darkness, Sky & atmosphere, Water, Grass & ground, Experimental closed by default),
**Debug** (Game status: level, frame rate, game threads; Disc files; Logs).
Removed: CPU registers, Memory, GS, DMA/IO, Kernel, IOP/SIF, RPC History, the Registers menu. PAD view moves into
Controllers. No graphics editor is deleted.

## Controllers (T117)
- List every connected gamepad (SDL gamepad devices only) by name and type, active one marked, live input indicator.
- Choice: Auto (default; follows the pad last used), a specific pad, or None. Keyboard is never listed and is always
  active alongside.
- Choice remembered between sessions. Unplugging the chosen pad falls back to Auto; it is picked up again on return.
- Non-goals: raylib frontend, button remapping, two players, rumble changes.
- Known limit: a device that registers itself as a gamepad cannot be told apart; it is listed and can be skipped.
