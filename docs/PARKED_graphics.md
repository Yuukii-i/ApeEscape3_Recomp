# Parked: graphics enhancements (parked 2026-12-07)

Reason (repo owner): finish getting the game working before adding extras. Do not resume or propose graphics work
until the owner asks.

## Where the code is
- Branch `recomp/scenery-shadows` in both repositories. PR #24 is open in each, not merged.
- **Pushed and confirmed in game:** everything up to PS2Recomp `cb77e68` (level-start hold: the game's own fade stays up
  until enhanced effects are ready, sound keeps running).
- **Local only, not pushed:** six PS2Recomp commits (below) and the parent doc commits after `c97cb06`.
  The parent repository's submodule pointer still points at `cb77e68`; do not move it until this work is tested.

| PS2Recomp commit | Task | What | Tested in game |
|---|---|---|---|
| f5abc5e | T111 | True darkness mode (silhouettes), per area | Yes: "it works"; game's glow sprites light nothing |
| 0c6f346 | T112 | Click-to-identify, `[emit]` / `[emitscan]` log | Yes: positions matched hand-placed lamps |
| ccb9a7e | T113 | Tool modes, neutral by default | Partly: only Emitter pick confirmed |
| 5ac1e7d | T115 | Emitter table, lights from glow sprites, 32-light budget | Yes: works but lights vanish when the sprite is off screen |
| c16abed | T115b | Remembered-emitter storage and F1 controls | **No** |
| f7cc805 | T115c | Remembered lights in runtime, repeat-frame fix, `[emitlight]` log | **No** |

All six build (Release, 2026-12-07 02:12). The current exe contains them.

## Made inactive when parking (local test config, reversible)
- `logs/enh_try/emitters.ini` renamed to `emitters.ini.parked` (rename back to restore lantern and carousel entries).
- `logs/enh_try/halloween_a.ini`: `dark.on=0` (set 1 to restore darkness). The older world.tint night look applies.

## Resume here: true darkness
Design: `docs/superpowers/specs/2026-12-05-true-darkness-design.md`. Plan: `docs/superpowers/plans/2026-12-05-true-darkness.md`.
1. Test T115b/T115c in Halloween: no flicker; walk past each lantern, turn away, light stays; restart, lights on at once;
   "Forget remembered" works; `[emitlight]` lines in the log.
2. Test the rest of T113 (Lamps, Fog, Grass, Beam tools).
3. T116 light rig templates: candle flicker, pulse, strobe, **rotating alarm** (two opposed cones). Check in PCSX2 first
   whether the game rotates the alarm and how on/off shows. Monkey alarm, buttons, gadgets never clicked yet.
4. T117 neutral base colour (level draws cannot be told apart from characters: use decoded scenery textures).
5. T118 wall shadows (shadow images per lamp, added to the level-start readiness list). 6. T119 character shadows.

Evidence (Halloween): lantern glow texture `a9a5bcc1e0c3d233` (64x64, additive, no depth write, 3 sprites); outer halo
`67926ad43fefb356`; carousel bulbs `d212cf20e6be647e` (18 sprites); large fog layers `edf40bce3ad686b0`,
`eb56419d9a7c5c6b` are not lights. Selective glow cannot take a mask (fx_bloom.frag has no mask input).
If lantern memory is still unreliable: look for the game's own light list in guest RAM with PCSX2.

## Other graphics items left open
- Earlier feature batch: object cloning freezes the game; reflective ground and gloss brush do nothing; weather looks
  cheap; light shafts stay on at night. Specs `docs/tasks/task22-24.md` (ground fix, water areas, real rain) never built.
- Untested: extra lamp shapes, light animations, selective glow and rim light, attach-to-object lights, fog presets,
  3D clouds, day cycle modes, snow trails and reactive sand.
- Water: only optimisation left; caustics and other levels' water parked.

## Related loose ends (not graphics extras, may matter later)
- Level-start hold: the music note sequencer does not tick during a hold (H-T110a); enhanced disk cache keys differ per
  visit (H-T102a).
- Performance and stutter work paused (18 ms microstutters, Silent mode 60).
