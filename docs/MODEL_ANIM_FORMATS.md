# Character models and animations: AE3 and AE2 formats (2026-12-19)

## Ape Escape 3
- Model (`I3D_BIN`): tree, bones, weights, bind pose, materials: see docs/tasks/MDL1.md. Player `pl_b`: 88 bones. [CONFIRMED skin capture, seaside_a]
- The model nodes carry no bone names. Motion files (`I3D_I3M`, 271 in the seaside_a capture) have a joint name table (`jnt_handR`, `jnt_legL1`, `jnt_hair1`, `loc_handR`...). [CONFIRMED capture]
- `I3D_I3M` header, as seen: u32 at +0x0C is probably the size, then counts, a float that may be the length, pointers, then 10-byte-spaced channel entries. [INFERRED, not decoded]
- `I3D_I3C` (16 files): purpose unknown.
- Open: which model bone each motion joint drives; channel types 2, 3, 0x0D-0x13; key compression.

## Ape Escape 2 (SLUS-20685, live PCSX2 memory, read only)
- No `I3D_BIN`: different, probably older format. Labels seen: `ANIM` (202-204), `MOTI` (115), `IDP` (85), `YIM` (380, probably textures). [CONFIRMED]
- `ANIM`: u32 version 1, u32 jointCount, u32 n (probably key count), then 0x50 bytes per joint: name[16], own index u8, parent u8 (0xFF = root), flags, scale xyz, rotation xyz (degrees), translation xyz, key data. Every block
  checked has a consistent tree. [CONFIRMED layout of names/parents; INFERRED meaning of the three vectors]
- Most person-like blocks share one 39-joint skeleton (jnt_stomach, jnt_chest, jnt_larm, jnt_lhand, 3 finger chains, jnt_hip, jnt_Lfoot1...). [INFERRED: the player]
- Animation name list in memory (`pl_run_shand`, `pl_jmp_s`, `pl_net_swing`, ...). Link from name to `ANIM` block not found yet.
- Joint names of the two games: 43 of 236 / 318 identical; the player skeletons differ, so a bone map is needed.

## Swap trial: Spike and Jimmy (2026-12-20, offline test, not in the game)
- tools/export_model.py exports the player (88 bones, 3606 triangles) to glTF; checked with a separate reader.
- The two OBJ models (about 1950 triangles each, 128x128 textures) have the game's scale. Lowering them by 0.97 units lines up feet and arms with the player.
- Nearest-surface weight copy from the player (jacket, spiky hair, goggles and wrist gadgets excluded, head and hair fixed to bone 34) posed with a captured game pose: body, hands, legs and shoes look right by eye. One pose tested.
- Known fault of the trial: Jimmy's wrist gadget followed the head, because the head rule used height only. Limit it to |x| < 4.
- Trial scripts: logs/mdl_tools (git-ignored). Next: a proper tool (Gemini), then drawing the model in the game.
