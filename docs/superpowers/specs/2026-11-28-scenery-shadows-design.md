# Scenery shadows: design

Status: draft, waiting for approval. This is the first buildable part of stage 3 ("whole level") in
`2026-11-27-enhanced-graphics-design.md`. The stage 3 trial passed on data from PCSX2
(`docs/ENH_LEVEL_DATA.md`).

## Intent

Buildings, walls and scenery cast real sun (or moon) shadows that stay put when the camera turns,
including shadows from things behind the camera. The same scenery data is the base for later placed
lamps, light shafts that respect walls, and ray tracing.

## Goals

- The renderer holds the fixed scenery of the zone the player is in, read from the running game.
- A debug view draws that scenery over the picture so alignment can be checked while playing.
- Soft-edged sun shadows from that scenery onto everything in the 3D picture, characters included.
- Shadow on/off, strength and softness, and sun direction, tuned live and saved per level and zone.

## Not goals (this part)

- Characters, monkeys or moving objects casting shadows. The game's own blob shadows stay.
- See-through textures: fences and railings may cast solid shadows.
- Lighting by surface direction, placed lamps, ray tracing.
- Any change to Original mode, the HUD, menus, movies or 2D transitions.

## Would count as failure

- Shadows that slide, swim or pop as the camera moves.
- Jagged or blocky shadow edges, or striped self-shadowing on lit surfaces.
- A visible hitch when entering a zone, or a lower frame rate than the budget below.
- A solid shadow from something that is not there (sky, a character's arms-out pose).

## Approaches considered

| | What it is | Trade-off |
|---|---|---|
| A | Shadow map drawn from the sun, applied in the existing effects pass using screen depth | No change to how the game's picture is drawn; works on any Vulkan card; limited sharpness over large areas |
| B | Ray-traced shadows against the same scenery | Sharper and more natural soft edges; needs ray-tracing hardware and much more groundwork |
| C | Shadows computed while each game surface is drawn | Best quality control; changes the point format defined in three places and the draw shaders |

**Proposed: A.** It reuses what exists, adds no processor work per drawn point, and everything built
for loading the scenery carries over unchanged to B.

## How it works

### 1. Reading the scenery
- Source: the game's model records in its own memory, as described in `docs/ENH_LEVEL_DATA.md`.
  Reference decoder: `logs/level/export_obj.py` with `viffix.py` (local only, not committed).
- Kept: records with flag byte `+0x32` equal to 1 and bounding radius up to 2000. [INFERRED] This
  drops characters, some moving parts, the sky and the very large backdrop layers. Checked on two
  views: the floors stay complete.
- First detail level of each model only. Positions go to world space with the record's matrix.
- Reading happens off the game and drawing threads. A new zone is accepted once two scans about a
  second apart agree, so a half-loaded zone is never shown. Later scans pick up changes.
- Until a zone is accepted, there are simply no scenery shadows.
- The data stays in memory. Nothing game-derived is written to the repository or shipped.

### 2. Debug view
A panel option draws the scenery as lines over the picture, using this frame's camera.
This is also the test that the renderer's camera and the record positions share one space, which is
[INFERRED] and not yet shown in our build.

### 3. Shadows
- The scenery is drawn once from the sun into a depth map covering an area around the player.
- In the effects pass, each pixel's world position is rebuilt from depth (already confirmed to work)
  and compared with that map. Edges are filtered to be soft; softness is a setting.
- The map moves in whole steps of its own grid, so edges do not shimmer while walking.
- When scenery shadows are on, they replace the current screen-space sun shadows. When the scenery is
  unavailable, the existing behaviour remains.
- The game's baked-in lighting stays; shadow strength per zone keeps scenes from going muddy.

### 4. The game's drawn shadows (added 2026-11-28)
Some scenery shadows are separate overlay geometry. A later step hides the confirmed ones, only while Enhanced
is on **and** our scenery shadows are actually showing. Otherwise the game draws them as always.

## Order of work and checks

| Step | Done when |
|---|---|
| 1. Read scenery, debug view | Zone entry logs piece and triangle counts; in castle and beach the lines sit on the game's walls and floor from several camera angles. **Pause: user checks it.** |
| 2. Sun shadows | Shadows are steady while walking and turning; screenshots on and off at fixed spots, judged by the user. |

Checks for both: Original mode looks and runs as before; at least castle (night) and beach (day);
changing zones and levels does not crash or leave the previous zone's shadows behind.

## Constraints

- Gemini writes the code from Claude's task specs; Claude builds, runs and measures.
- No edits to existing headers (a full rebuild takes hours). New code goes in new files.
- Everything behind a switch. Vulkan only.
- Frame budget: locked 60 on the test laptop at 1080p; added processor time on the busiest thread
  under about 1 ms.

## Left to the builder

Shadow map size and filter, bias method, scan scheduling, how geometry is handed to the renderer.

## Risks and open questions

- Our build's memory may not match PCSX2's layout exactly. Step 1 shows this early.
- Flag `+0x32` and the radius limit are rules from two zones. Another zone may need a different rule.
- Records are found by pattern search, not through the game's own object list. Good enough so far;
  finding the list is the fallback if scans give false or missing pieces.
- Other drawing routes (`0x25364C`, `0x2692DC`) are unexamined; something drawn only that way would
  cast no shadow.
- The game uses two cameras in some frames; the renderer already picks the one drawing most points.

## Character shadows (approach approved 2026-11-28)

**Approaches considered:** A: reuse the posed triangles the game already sends the renderer each frame (picked);
B: decode skeletons and animation and pose them ourselves (off-screen characters too, much more reverse engineering);
C: capture inside the game's posing routine (more fragile than A, same gaps).

- The skinned path hands the renderer finished points in the camera's space; world position = inverse(camera) * point.
- Those triangles are drawn each frame into a second, small sun map near the camera, combined with the scenery map.
- Only characters drawn this frame cast. Triangles that go through the game's clipping path are not included.
- Step 1: pick the triangles and show them (user checks). Step 2: shadows. Step 3: hide the game's blob shadows,
  only while ours show, with the existing keep switch.
- Unproven: that the triangle set is complete (including sides facing away from the camera), and that only
  characters use this path.


## Near and far scenery maps (user approved 2026-11-29)

The single scenery map (2000 units wide around the camera) left distant scenery unlit by it, so the covered edge moved
with the player, and nearby edges were jagged. Replaced by two maps: a near one (500 units wide, ahead of the camera,
four times sharper) and a far one fitted to the whole level, redrawn only when the level or sun changes.
Character shadow gaps keep the previous character map for a few frames. Frame generation also causes blinking with
effects on (hypothesis FG1); that is a separate, open issue.
