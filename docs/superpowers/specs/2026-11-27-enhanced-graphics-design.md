# Enhanced graphics: design

Status: approved by the user (2026-11-27). Replaces the draft parts of `docs/OVERHAUL_PLAN.md` and
`docs/LIGHTING_PLAN.md` where they differ.

## Intent

The look of a PS4-era remake on the same game: warm sunlight, soft real shadows, glowing lamps,
haze and light shafts, soft background blur. Same models, same textures, same art direction.
The data gathered for it is later reused by frame generation and, possibly, ray tracing.

The user's reference pictures (not in the repo): a meadow with a sunlit cabin, soft tree and
character shadows and a blurred distance; and an indoor stage with coloured spotlight beams,
glossy highlights and the character's shadow on the floor. Those pictures also show higher-detail
models, textures and grass. Those parts are **not** in scope; only the lighting and mood are.

## Goals

- An **Original / Enhanced** switch. Original looks exactly as today and costs nothing extra.
- Shadows from a sun and from characters; added lamps and coloured lights; bloom; depth of field;
  fog and volumetric fog; light shafts; soft darkening in corners; colour grading; water
  reflections.
- Each level and zone tuned by hand, live, with sliders.
- Shadows and light stay steady when the camera turns (the reason for stage 3).

## Not goals

- Ray or path tracing.
- New or changed models or textures. (Small added geometry was excluded here at first; it is in scope again, below.)
- Frame generation (separate later work).
- The OpenGL backend: Enhanced is Vulkan only.

## Would count as failure

- Wrong lighting that breaks the game's palette and mood (the GTA Definitive Trilogy problem).
- Effects touching the HUD, menus, movies or 2D transition screens.
- Original mode changing in look or speed.
- Random blur. Motion blur is optional and **off** by default.

## What is known

Measured on one castle frame (`docs/HYPOTHESES.md` GEO1):

- One view-projection matrix for the whole frame (VU1 memory 998..1001). Object matrices are
  separate (978..981).
- Unit surface normals on all skinned and rigid points; none on clipped points (about 1,000 of
  59,000).
- About 3,700 draws and 59,500 points.
- No game lights were recorded in that frame. Open question: none used there, or the recorder
  misses them.

From the code:

- The Vulkan renderer draws into one 8-bit colour image and a 32-bit depth image that cannot yet
  be sampled. There is no post-effect stage.
- The fast path hands the renderer clip-space points (position, colour, texture coordinates, fog),
  so world positions follow from the camera matrix. It does not carry normals or the camera matrix.
- Level lighting is largely painted into the models' point colours.
- The game tests object bounds against the view before drawing (`testFrustumAabb`,
  `sub_003BA898`; see `docs/EE_GFX_DATA_MODEL.md`).
- A scene recorder exists (`PS2X_SCENE`), but its dump path draws the player white. It is a
  diagnostic, not the path to build on.

## Approaches considered

| | What it is | Trade-off |
|---|---|---|
| A | Effects on the finished picture, using depth and the camera | Small and safe; no real shadows or lights |
| B | A, plus world positions and normals of what the game draws each frame | Real shadows and lights; off-screen things cast nothing, so shadows can pop |
| C | B, plus the whole fixed scenery of each level held by the renderer | Steady shadows and a base for ray tracing; largest, and one part unproven |

**Picked: C**, by the user, built in the order A, B, C so each stage shows results and nothing is
thrown away. The user accepts a long project and per-level tuning.

## Stage 1: screen effects

- The camera matrix and the game's depth mapping reach the renderer each frame.
- The world is drawn as today. When it is finished, the effects read a copy of it and its depth,
  work in higher range colour, and write the result back. The HUD and other 2D are drawn on top.
- Effects: bloom, depth of field, distance and height fog, soft corner darkening, simple light
  shafts, colour grading. Each has an on/off and a strength. Start subtle.
- The game's own fog stays; added fog is on top of it and can be zero.
- Switch and sliders live in the existing debug panel (F1), saved to the settings file.
- Profiles per level and per zone: the game's stage names carry both (`woods_a`, `woods_b`). A
  level file (`woods.ini`) applies to all its zones; a zone file (`woods_a.ini`) overrides it; then
  `default.ini`. They hold sun direction and colour, ambient and effect strengths, reload while the
  game runs, and have "save" buttons.
- The tuned profiles are a normal bundled part of the port (`enhanced/levels/`), committed. They
  hold only our own numbers. The whole overhaul can always be switched off.
- The current stage name is read from game memory (`0x649650`, to be confirmed in PCSX2).

Done when: the user can walk a level, switch Original/Enhanced, tune it and keep the result.

## Stage 2: live 3D shape

- Each drawn point also carries its normal (world position already follows from the camera).
- Sun shadows, character shadows, and added point and spot lights placed from the panel
  ("put a light at the camera").
- Fog and light shafts that respect shadows.
- Water reflections (screen-space), with water identified by its textures.
- Added light multiplies with the painted-in lighting, with a per-level strength, so scenes are
  not lit twice. Where a real shadow replaces the game's own blob or volume shadow, the game's is
  hidden in Enhanced.
- Find out where the game's real-time lights are used and reuse them if worthwhile.

Done when: shadows and lights work in a tuned level, and the user has judged how much popping
there is.

## Stage 3: whole level

Starts with a trial, run early (alongside stage 1) because it is the unproven part. Candidates:

1. Read the level's mesh and placement data from game memory.
2. Make the game's view test accept everything at chosen moments and keep what it draws.
3. Fallback: remember fixed scenery as the game draws it during play.

The trial passes if it yields the fixed scenery of the first castle area, including parts behind
the camera, lining up with what the game draws. Characters, monkeys and moving objects keep coming
from the live data of stage 2.

Level geometry is taken on the player's own machine from their own copy. It is never committed or
shipped.

If candidates 1 and 2 both fail, report that to the user before building the fallback.

## Constraints

- Claude specifies and measures; Gemini writes the code.
- Avoid header changes (hours-long rebuild). The point structure is defined three times, in
  `gs_frontend.cpp`, `rd_view.cpp` and `vu1_func.inc`; keep them identical.
- Every step is behind a switch and leaves the game playable.
- Frame rate: locked 60 with Enhanced on the test laptop (RTX 4060, 1080p). The graphics card has
  room; the processor does not. Any added processor work is measured with back-to-back runs, and
  the budget is about 1 ms per frame on the busiest thread.
- Effects have quality levels so weaker machines and later ports can turn them down or off.

## How it is checked

- Original mode: same replay spots before and after, no visible difference and no added frame time.
- Enhanced: screenshots of Original and Enhanced at the same spots, judged by the user.
- At least one outdoor level, one indoor level, one night level and one level with water.

## Left to the builder

Shadow map layout and resolution, blur and bloom methods, image formats, profile file format,
panel layout.

## Open questions

- Names and placement of the switch in the game's own options menu (later).

## Added later: small scenery geometry (user, 2026-11-29)

In scope as a planned later stage: very simple added geometry such as grass blades and pebbles, with a fake wind
sway for blades. The game's own models and textures stay unchanged.

- Placed on suitable surfaces of the level scenery we already read; surface material names are the first thing to try
  for choosing them (not yet checked on a grassy level).
- Drawn only in Enhanced, switchable, tuned per level and zone. Must match the ground colour, sit correctly behind
  characters and scenery, and take fog and shadows.
- Order: after the lighting work (sun and shade colour, surface shading), so it is lit correctly from the start.
- Nothing game-derived is stored: placement is computed on the player's machine.


## Added later: visible sun and moon (user observation, 2026-11-29)

While playing, the user expected to catch the sun in their face. Wanted: a disc and glow in the light's direction,
with a lens flare, hidden behind geometry; the same system serves as a moon. Per level/zone, switchable. Keep the
game's sky: where it already paints a sun or moon, draw no disc and aim the light at it. This is presence, not a
lighting fix; it goes with or after the warm sunlight / cool shade work.

## Sunlight and shade (agreed 2026-11-29)

Goal: lit places read as sunlit and shade as shade, without relighting from black. The game's painted-in
lighting stays the base; light is pushed up or down from it. Always switchable, strength per level and zone.

Approaches, all three to be done in this order, each judged by the user before the next:

- A. Tint by shadow: sunlit areas warmer and brighter, shadowed areas cooler and darker, from the
  existing shadow maps. Smallest. Includes pointing our shadows at the sun the game draws.
- B. A plus surface direction: shade gradually by the angle to the sun, estimated from depth. More volume;
  low-polygon models may look faceted.
- C. Real surface normals carried from the model data. Smoothest, largest.

Not now: placed lamps, night levels going near black.

## Atmosphere (agreed 2026-11-29, before step B)

Haze that warms toward the sun, light rays that follow our shadow maps, softer bloom and gentle highlight
roll-off. All have settings in the level and zone files so they can be tuned while the game runs. The older
screen-space light shafts stay as they are. No ray tracing. Judged by the user on the beach.

## Free camera (agreed 2026-11-29), then placed lights and beams

A floating camera for placing light sources and hand-placed light beams (screen-space and shadow-map rays give no
clear beams with the sun out of view). It moves the game's own camera, so the game draws and culls from there.
Controls: one key on/off, hold right mouse to look, W A S D move, Q/E down/up, Shift faster, wheel changes speed.
The game keeps running and gets no pad input while flying. Original and Enhanced both.
Hook: the camera view-matrix builder (0x406558, called from 0x359EF8; golden_pcsx2.md s33).

## Placed lamps (agreed 2026-11-29); hand-placed beams follow

- Placed from the free camera at the camera's position; edited in an F1 list (colour, strength, size, move to
  camera, delete). Per zone, in `<stage>.lights.ini` beside the settings files, reloaded when the file changes.
- A lamp adds light to what is already painted (multiplies the picture's colour), fading to zero at its radius.
  No shadows from lamps yet. Up to 32 per zone. Enhanced only.
- Markers show where lamps are while the free camera is on.
- Later: beams (position, direction, width, length, strength); a key that brings the character to the camera.

## Night levels and mouse placement (agreed 2026-11-29)

- World brightness, world tint and sky brightness per level/zone: they dim and tint the painted-in lighting
  before lamps are added, so lamps keep full strength. Halloween gets a bundled night starting point.
- In the free camera the mouse places lamps on level surfaces: preview dot, left-click to place or select, drag
  to move. Picking uses the level's fixed scenery, so it does not land on characters or moving objects.
- Open: some lamps look noisy; cause not yet known.

## Queue built without play testing (agreed 2026-11-29), each with its own on/off

1. Hand-placed light beams. 2. Painted fog volumes (user request: a brush to paint fog; current distance fog is
not convincing). 3. Lamp glow and flicker. 4. Surface-direction shading (step B), off by default. 5. Undo.

### Painted fog: look (user, 2026-11-29)

Should look natural: uneven and wispy (noise), always slowly moving, and varying from very soft to dense.
So each painted patch has its own density (soft to thick), and settings give wispiness, drift speed and
direction, and slow thickening and thinning over time. This means stepping through the fog with a moving
3D noise, not a flat tint.

## Grass (agreed 2026-11-29)

- Placed with the brush only, never from texture matching, so it can go on any surface (mossy stone too).
  Each stroke has blade height, density and colour; there is an eraser.
- Real 3D curved blades fixed in the world (no camera-facing cards), instanced on the GPU, clumped, thinned
  with distance, drawn before the screen effects so shadows, lamps, fog and night apply.
- Built in three steps: G1 blades and brush; G2 travelling wind gusts with strength and direction;
  G3 characters push blades aside and they spring back. Grass casts no shadows at first.

## Performance readout (before grass)

On-screen frame rate and frame times, with graphics-card time split by part.

### Grass control (agreed 2026-11-29)

- Per patch: centre height and edge height (hill, lawn, bowl), soft edge that thins blades toward the rim.
- "Place once": a click stamps one patch exactly as previewed; dragging still paints.
- Sculpt tools on existing grass: taller/shorter, thicker/thinner, recolour.
- The brush preview shows the true size and the height shape. Much denser by default, higher maximum.

### Grass tools, second round (user, 2026-11-29)

Wanted: ignore geometry that goes up (fences, poles, pipes); more brush shapes and a point-by-point area
selector; hotkeys borrowed from other editors; pick a colour from the world and match ground colour,
optionally removing blades on ground of a very different colour; an eraser for single blades; fix the two
"Density" sliders changing each other.
Order: (1) fixes, stay-level, trim eraser, hotkeys; (2) shapes and area selector; (3) colour tools.
Note: decoded scenery has no textures, so colour tools need another source (to be agreed).

Colour tools, agreed (user, 2026-11-29): sample from what the camera sees (grass and effects hidden for that
frame), at the time of painting; store the sampled colours with the patch so they stay from any angle.
Alt+click picks a colour; "match ground" tints blades from the ground under them; blades on ground too
different from a reference colour can be removed, with a tolerance. Ground hidden from view is not sampled.

### Brush aids (user, 2026-11-29)

Fog brush preview shows the volume's height; a "no stacking" option for fog and grass brushes; a view-only
switch that draws fog in a glaring colour to see where it is. Then shapes and area selector, then colour tools.

### Our sun: see it, aim it, show it (user, 2026-11-29/30)

Next task after BR1, before shapes and area selector. User found a level whose drawn sun sits under the map,
so pointing our light at the game's sun would break the lighting there.
- Editor marker showing where our sun is, with an arrow when it is off screen, and its height and compass angle.
- Aim it: from the camera view, and with height and compass sliders.
- "Point at the game's sun" refuses a sun below the horizon and says so.
- Per level/zone: a visible sun (or moon) drawn in the sky at our direction, hidden behind scenery, with size,
  colour and glow, for levels that have none.

### Parked and later (user, 2026-11-30)

- Painted fog does not feel as expected; revisit later (what exactly was expected is still to be asked).
- After the brush tools: copy level geometry and place copies (e.g. woods_a trees outside the map to fill
  empty areas that lighting and shadows now reveal). Needs investigation first: decoded scenery has shapes only,
  no textures or colours.

Shapes and area selector, split: SH1 circle/square/rectangle with rotation (grass; fog painting stays round),
then the point-by-point area selector for grass and fog.

### Geometry copy: user's proposal (2026-11-30)

Reuse the area selector: outline the object, set bottom/top to make a visible box, highlight what will be
grabbed, then take everything inside, or only triangles connected to a clicked part; trim the selection.
Place copies with rotate, scale and undo; copies should cast shadows. Open (not investigated): getting
textures and colours (capture the game's draws). Copied game content stays local, never committed.

Area selector follow-up (user, 2026-11-30): areas obey Stay level, so geometry clearly taller than the
selected area gets nothing; the selection stays after filling (switch brush and refill); outline colour tells
the use: grass green, fog cyan, geometry copy orange (later).

Colour tools design (COL1): sample the painted colour from the effects colour copy with grass hidden for that
frame; read back only the needed pixels, a frame later, never waiting. Ground colour is sampled on an 8x8 grid
per patch or area and stored with it.

### Finishing the grass (user, 2026-11-30)

Grass looks flat and out of place and is stiff. GL1: shine on the blades, light through them when backlit,
rounded blade lighting, roots blending into the ground colour, and travelling wind gusts. GL2: characters push
blades aside and they spring back (was step G3). All strengths adjustable per level and zone.

### Grass references (user, 2026-11-30)

Current grass suits grass that should stand out, not grass as an extension of the ground. The user loves
Breath of the Wild's grass and suggests presets. One reference shows grass lit with the terrain's normal
(uniform shading that merges with the ground) next to per-blade normals.

Grass presets approved (user, 2026-11-30): Meadow, Tall field, Tuft, chosen per patch and mixable. Flowers later.
Order: GL2 presets; GL3 screen effects treat grass pixels as ground (grass mask); GL4 characters push grass.

GL3 design: grass is drawn a second time into a small mask (surface normal and ground weight); the screen
effects blend their normal toward it and fade out ambient occlusion there. Pixels without grass are unchanged.

GL4 approved (user, 2026-11-30): the ground should look soft. Blades take the colour of the ground under them
at draw time, no darkening on Meadow, wider and many more blades with soft tips, thinning with distance.

### Wind rework (user, 2026-11-30), before characters push the grass

Current wind looks robotic: all grass gets the same wind and gusts look like an animation restarting abruptly.
Wanted: uneven, soft wind, with control from very calm to aggressive. Design: several layers (slow broad
gusts, ripples, flutter) with warped irregular fronts and lulls, per-blade stiffness and lag, never-jumping
noise; controls for strength, softness, gust size, speed, and Calm / Breeze / Windy / Storm presets.

Ground colour from a hidden picture (agreed 2026-11-30, replaces screen sampling): each frame the level's
solid static geometry alone is drawn into its own colour and depth images; grass takes its colour there.
Characters, enemies, particles and blended effects are left out. A debug view shows the picture. Later the
same replay of game draws is the groundwork for copying objects.

## Grass colour from level textures (agreed with user)
- Screen-based colour (screen grab, hidden ground-only picture) always catches props and enemies; dropped for grass colour.
- Each blade takes its ground colour from the texture of the triangle it grows on (texture coordinates from the model data,
  material index per batch, named textures from the level's TIM2 table). Computed once at scatter time, no per-frame cost.
- Level lighting is recovered as the median ratio between the paint-time screen samples and the texture colour per stroke.
- Verified offline on a beach snapshot: 293/293 level batches matched texture by name and id. Same data will serve the
  geometry copy tool.

### Grass reacting to characters (approved 2026-11-30: push field)
- A small top-down field around the player records how grass is pushed; every cell is a damped spring.
- Pushers: the player, monkeys and enemy robots (their feet position and size). Gadgets and parked models do not push.
- Blades part away and flatten a little underfoot, spring back with one or two soft wobbles in about a second.
- Characters well above or below the grass (jumping, other floors) do not flatten it.
- Per level/zone controls: push strength, reach, spring speed, wobble. Only grass within about 200 units reacts.
- Chosen over direct per-blade pushing, which cannot wobble or leave a trail.

## Planned visual work (user list, 2026-11-30; each item gets its own design before building)
- Light beam placement preview (today the result has to be guessed). The preview moves on its own, not with the camera,
  so one can fly away and check where it goes before confirming.
- Volumetric fog that looks soft and natural, with light rays piercing it (current fog reads as a flat layer).
- Geometry copy (area selector + box, stamp copies; see the proposal above). After the fog.
- Visible stylised wind streaks, cartoon style.
- Fluffy snow that characters push, leaving trails.
- Something for sand: a layer on top that is not flat and reacts (look not decided yet).
- Shiny, somewhat reflective water.
- Reflective ground with strong control (dry sand barely shines, wet stone clearly does).
- Glow/bloom on specific things: buttons, gadgets, enemies, lasers, shockwaves.

### Beam preview (agreed 2026-11-30)
- B starts a draft pinned in the world with Source and Target handles; the camera stays free.
- Click or drag handles on surfaces, Alt+wheel for height, Ctrl+wheel width, Shift+wheel spread; Enter confirms, Escape cancels.
- The draft shows the real light plus an outline and the landing ring. Saved beams can be re-edited the same way.
- Preview and handles confirmed good by the user (2026-11-30). The look of the light beams themselves is a problem and is
  parked (what is wrong is still to be described); revisit alongside volumetric fog.

## Volumetric fog (approved 2026-11-30: one 3D fog system)
Reference (user's beach picture): crisp nearby, pale bright haze far away, warm toward the sun and cooler in shade,
wide soft rays between buildings, very smooth with no blobs.
- Camera-aligned 3D grid; each cell gets fog density and the light reaching it (sun through the shadow maps, sky tint,
  later lamps and beams), blended over frames, accumulated front to back and applied by scene depth.
- Density range from faint haze to completely opaque. Required cases: bay mist; thick low fog for the Halloween level;
  a sea of cloud filling the void in the mountain level so one cannot see past the fall (covers pixels with no geometry
  too, soft billowing top, brighter on top than deep inside).
- Per level/zone; old fog stays selectable until the new one is preferred.
- Steps: (1) level haze + height layers with sun and shadows; (2) painted volumes feed the same grid, drifting;
  (3) lamps and beams light it, revisit beam look; (4) presets (reference beach, bay, Halloween, mountain cloud sea).
- Limit: rays only appear where something blocks part of the sun.
- Step 1 accepted by the user on the mountain level (2026-11-30): "pretty good" against the original. To improve later:
  the fog's resolution. Observed in the screenshot: haze covers the sky completely; add a control for that in step 2.
- Step 2 (painted volumes in the fog grid, sky amount) confirmed by the user 2026-11-30.
- Step 3: lamps light all fog; placed beams drawn as separate soft rays (user: good, 2026-11-30).
- Follow-up (user): option to make a beam come from the sun, so its start is never visible: one picks only where it lands,
  the direction follows our sun, and the sun itself covers the origin.
- Beams from the sun (origin hidden by the sun): user confirmed 2026-11-30 (VF5).
- Live tuning together on seaside_a (2026-11-30): accepted look = exposure 0.92, contrast 1.12, saturation 1.2, light split 0.45,
  AO 0.44, shadows 0.25, bloom 0.022 over 0.85, screen rays 0.12, haze 0.00009 from 600, haze on sky 0.5, warm faint sun beams
  (0.05-0.08). Lesson: the eye strain came from clipped highlights and dark shade side by side, not mainly from bloom.

## Bounced light (approved 2026-11-30: baked bounce)
- When a level loads, sunlight reflecting off the static level surfaces (with their texture colours) is calculated in the
  background and stored at points spread through the level; redone if our sun moves or the level geometry changes.
- Every pixel, characters included, receives it: warm light from sunlit floors, colour picked up from nearby surfaces,
  soft sky light in the open and darker tight corners. Only static level geometry throws light.
- Per level controls: strength, colourfulness, sky fill, and a view showing only the bounced light.
- Steps: (1) calculation + view, check light lands correctly; (2) blend into the picture and tune together.
- Chosen over screen-space bounce (pops and shimmers) and live sun-view bounce (cost, leaks through walls).
- Sun angle stays the game's own (user).
- Step 1 confirmed 2026-11-30: debug view shows warm bounce on walls beside sunlit floor; bake 5.2 s, 29680 probes. Noise grain from the reconstructed normals to be fixed in step 2. One run stuttered badly right after a build; the next ran at 60.
- Step 2 confirmed 2026-11-30 (bounce blended into the picture, smooth normals). Beach look accepted with bounce strength 1.02, sat 1.1, sky 0.65, plus ao 0.6 / radius 7, sun shadows 0.33, form 0.3 smooth 1 (sky tint 0.93,0.98,1.1).
- Beam work finished: user confirmed the smoother sun beam flare (2026-11-30).

## Surface relief (approved 2026-11-30: bumps from level textures, then parallax)
Goal: floors, walls and sand look like they have depth. Lighting only; silhouettes and collision stay flat.
Approaches considered: (A) guess bumps from the screen picture: quick, but shadow edges and paint become fake ridges.
(B) height maps from the level textures, laid on the decoded level geometry: stable, ignores shadows and characters, per material.
(C) B plus parallax. Chosen: C, built in steps.
1. Height maps from level textures + debug view.
2. Lit bumps (sun, bounce light, lamps).
3. Parallax: shift lookups into the game's own rendered picture (no redraw, keeps its shading); never pull character or object pixels; fade at low angles and distance; depth per material (zero allowed). Untested idea.
4. Tool to point at a surface and tune its material (also the basis for wet stone vs dry sand later).

Status 2026-11-30: PARKED after step 2 by user choice. Heights (with a thin-gap variant that avoids dents) and lit bumps work.
The main limit is the very low resolution of the level textures. Parallax and the per-surface tool are deferred.
Possible later feature: sharper textures (upscale or replacement), which would help the floor more than further bump tuning.
Next: depth of field.

## Depth of field (approved 2026-11-30: proper lens blur)
Goal: sharp character and play area with a soft distance, and a strong cinematic look on demand (focus on a pole, world blurs).
Approaches: (A) tune the existing mip-chain blur: cheap but smeary. (B) new circle-of-confusion gather blur: chosen.
(C) B plus a foreground blur that spreads over sharp things: possible later, B must not block it.
Focus choices: character (default), where you look (screen centre), fixed distance. Focus glides, never snaps.
Fog, beams and grading blur with the scene; HUD stays sharp. Wide blur range; bright spots can form soft discs.

## Water (approved 2026-12-01: replace the game's water with our own)
Chosen over (A) shining only the game's water pieces and (B) an effect layer over the game's water.
Style: Mario Sunshine rather than Wind Waker (the game is anime-like): clear turquoise shallows to deep blue far away,
visible bottom, lacy white sparkle pattern, wavering reflections, bright splashes.
Waves: wilder far away; tame where playable, never through characters (at most ankle height). Visual only.
Placement: the level's own sea model where it exists (beach: sea_a_sea01, y about -166; sky: sea_a_bg01/bg02);
brush or box with a height for other water.
Reflections: reflection probe (cube map) as base, on-screen reflections on top for characters and near objects.
Steps: 1 find, show and hide the game's water. 2 our surface (waves, depth colour, clear shallows, sparkle).
3 reflections. 4 shoreline foam and drying wet sand. 5 ripples, splashes, wet footprints.
Level data oddity (beach): the seabed (sea_a_base, y -208) has a triangular gap about (51,-862) (212,-638) (268,-820),
invisible in the game because the water covers it. Step 2 must take water depth from a seabed height map with gaps filled
from their surroundings, so holes never show as deep dark patches. Expect similar gaps in other levels.
Later (user, 2026-12-01): water light patterns, mainly for cave levels: (a) rippling light on the bottom under water
(caustics), (b) rippling light thrown up onto nearby walls and ceilings. Per level strength.
Water look revision (user, 2026-12-01): "drinkable" water, bright anime lagoon mixed with realism, before further shore work.
Order: (1) clear absorbing water, light patterns on the floor, screen reflections, fine ripples and glints, calm reflective
distance; (2) shore as a thin moving sheet of water with foam lip and wet sand; (3) character rings, wake, splashes;
(4) draw water before see-through geometry (fence artefacts). Later: objects under water (pebbles, shells).
