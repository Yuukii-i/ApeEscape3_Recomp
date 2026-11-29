# Level geometry from game memory (stage 3 trial, started 2026-11-28)

## Result so far
Zone geometry can be read from EE RAM, independent of the camera. [CONFIRMED pcsx2 RAM dump, castle_a]
A top-down plot of points read from model instances shows the castle layout, including parts behind the
camera (images and scripts in logs/level/, git-ignored; the dump itself is not in the repo).

## What is known
- Model instance record: world matrix +0x50..+0x8F (last row translation), bounding sphere +0xC0 (xyz, radius .w),
  LOD array pointer +0x3C, count +0x40; LOD entry (0x80): model +4, range +0x30/+0x34. [CONFIRMED dump]
- Instances are drawn by 0x26831C (view sphere test, LOD choice) then 0x3B45E8 (mesh parts). 0x3B45E8 has two other
  callers (0x25364C, 0x2692DC) whose objects were NOT looked at. [CODE]
- Scenery pieces sit at identity placement with vertices already in world space. [CONFIRMED dump]
- Vertex positions: VIF UNPACK V4-32 to VU address 0x1DC..0x22B inside the model data; .w = 1.0 always.
  99% of decoded points fall inside the game's own sphere for that model. [CONFIRMED dump]
- Snapshot: 98 instances, 85 models; 5 sky-sized; 29 gave points (5987); 64 gave none.

## Mesh format (step 2) [CONFIRMED pcsx2 RAM dump, castle_a]
- Model file: "I3D_BIN" header; resource tree starts at model+0x10. Node (16 bytes): data, (type<<24 | child count),
  child array (0x10 stride), extra. Mesh part = type 0x2D; batch table = type 0x56.
- Type 0x56 data: 16-byte entries (pointer, DMA chain A, (verts<<8 | flag), DMA chain B).
- Chain A (VIF): points, V3-32 (masked, cmd 0x78) or V4-32, at VU address 0x1DC+i (character batches load two groups);
  normals at 0x22C+i when present.
- Chain B: per group of up to 20: V2-16 at address 3 = (point number | 0x8000 "no triangle", flags), V3-32 at 0x17
  and V2-32 at 0x2B (UV/colour, not decoded further), then MSCAL 1. Triangle = entries j-2, j-1, j when j is not flagged.
- World position = instance matrix at +0x50 (rows) applied to the point.

## First full export (logs/level/castle_a.obj, git-ignored)
57 of 98 instances decoded (36 none, 5 sky-sized skipped), 198420 points, 227756 triangles, 99.5% of points inside
the game's own spheres. Open: 18849 triangles refer to point numbers not found; long sliver triangles visible;
normals on only 7135 points (scenery batches mostly carry none, as far as decoded); textures/materials not decoded.
Scripts: logs/level/*.py (run on the RAM dump beside them).

## Not known
- The 36 instances that still decode to nothing.
- UV/colour layout, texture and material per batch.
- Whether other object types (the two other callers) hold more scenery.
- Whether all of a zone is resident in every level; streaming; dynamic/animated scenery.
- The MonkeyCam inset is a second 3D view (user screenshot); not yet shown to be the second camera we measured.
- Game lighting: VU light handlers did not run in hub/seaside_a (docs/VU1_MAP.md), light is baked into colours.

## Second level (2026-11-28): seaside_a, PCSX2 snapshot, decoder unchanged
81 instances decoded, 8 none, 3 sky-sized skipped; 106030 points, 115875 triangles, 98.1% inside own spheres;
8071 triangles with missing points; normals on 7935 points. Town, streets and buildings recognisable
(logs/level/seaside_a_*.png). Holes visible. Our build's memory has not been tested.

## Gaps closed and camera check (2026-11-28, later) [CONFIRMED pcsx2 snapshots]
- Skipped triangles were points sent as V2/V1 with the other components from STROW/STCOL under STMASK; running the
  VIF registers (logs/level/vu.py) leaves no unresolved triangle in castle_a or seaside_a.
- The instances with no mesh are empty (radius 0): no geometry is lost there. Earlier "36 pieces missing" REFUTED.
- Game camera in RAM: view matrix at 0xCE2DC0+0xE0, projection at +0x220 (also at 0xB72DC0). Player position
  projects to the player's feet in the paused picture.
- seaside_a rendered from that camera matches the game picture by eye; with all pieces, 99.7% of the screen is
  covered (83.2% when pieces with radius > 2000 are skipped: the ground is one of those, so size cannot identify sky).
- Open: characters need bone matrices; the railing shows as solid (probably a cut-out texture, not checked);
  the sky must be told apart from ground before casting shadows; our build's memory not tested; 0x25364C/0x2692DC
  paths not examined.

## Corrections (2026-11-28, depth-tested re-check)
These replace the matching statements above.
- Each type 0x56 node is ONE batch (its first 16-byte entry). The earlier reader ran on into the neighbouring
  entries and repeated batches. Real counts: seaside_a 30,256 triangles, castle_a 43,002 (not ~125k / ~250k).
- The ground is NOT shown to be one of the huge pieces. Beach, game camera, z-buffer: ordinary pieces cover 82.9%
  of the screen; part of the missing area is paved floor in the game, where our data has only the sky dome behind.
  The 99.7% figure counted that sky and does not mean the geometry is complete. OPEN: where those floor
  triangles come from.
- Checked and not the cause: DMA chain truncation, empty batches, type 0x53 records (68 of 69 share the vertex
  chain a normal batch already uses). Not yet examined: 33 models in RAM with offset-based (unrelocated) trees
  and no readable batches; the other draw callers 0x25364C / 0x2692DC.
- Export script: logs/level/export_obj.py (one object per instance).

## Floor holes solved (2026-11-28)
- [CONFIRMED RAM dumps] Chain B uses VIF filling writes (STCYCL cl=0, wl=20): such unpacks take NO stream data.
  The reader skipped data for them and swallowed later index groups (6,591 beach points had no triangle; now 0).
- Each index group is padded to a multiple of 4 with all-zero entries (up to 3); trim them, or long stray
  triangles to point 0 appear. [INFERRED: no stored length found]
- Real counts: seaside_a 41,629 triangles, castle_a 50,871.
- Game camera, z-buffer, ordinary pieces: beach covers 91.5% (rest is sky in the PCSX2 frame), castle 99.5%
  (castle_a dump geometry, camera read live from a paused slot-6 frame). Floors complete in both views.
- With all points used, the player model assembles correctly in bind pose (arms out), not in its animated pose.
- Supersedes the "floor triangles" OPEN item and the counts above. Reader: logs/level/viffix.py + export_obj.py.
- Not shown: completeness of parts of either level outside these two views.

## Up axis and the game's own shadows (2026-11-28)
- [CONFIRMED beach/castle RAM dumps] Game view matrix maps world +Y to screen up. Earlier "world up is -Y" was
  wrong, and OBJ exports made with it were upside down (re-exported unflipped).
- OPEN: `fx_effects.frag` and `default.ini` (`sun.dir` y -0.8) assume -Y up; settle with the scenery debug view.
- [CONFIRMED beach dump, geometry] The dark patch by the table: a ray hits `piece_91d360` 0.5 units above the floor
  piece; a lit spot hits only floor. All 115 level triangles of that piece, and all 208 of `piece_91da00`, hover
  above another surface. [INFERRED] these are drawn shadow overlays; colour/blend state not decoded.

## In-game results (2026-11-28, our build)
- [CONFIRMED log] Decoder counts in our build match the PCSX2 dumps (castle_a, seaside_a).
- [CONFIRMED user] Debug lines sit on the scenery without drift: the renderer camera and record positions share one
  space, +Y up.
- [CONFIRMED dumps] Models containing a type 0x31 node are skinned (enemies, monkeys, player); they carry flag
  `+0x32` = 1 too, and are excluded. [INFERRED] radius-15 records with this node are small animated objects.
- [CONFIRMED user] Sun shadows from the scenery look correct on the beach and can be aimed to match the game's light.
- Not measured: back-to-back frame time with shadows off/on; Original-mode picture comparison.

## The game's drawn shadows (2026-11-28, built)
- Materials are tree nodes of type 0x25; the node's 4th word points to the name. Shadow materials contain `kage`.
- Some models mix objects and their shadow material (level select table, platform). Only models whose materials are ALL
  `kage` are skipped; mixed models draw as always and their shadow part still shows next to ours.
- [CONFIRMED user] Beach and level select: no missing geometry; beach game shadows gone, ours match PCSX2's placement.
