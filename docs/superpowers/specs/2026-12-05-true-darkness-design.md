# True darkness lit by lamps: design

Date: 2026-12-05. Status: waiting for approval.

## Intent
In the Halloween level and in interiors, places must be truly dark and what the player sees must come from lights.
The current night model does not do this: the finished game picture is multiplied by `world.tint * world.brightness`
(0.35, bluish, in Halloween) and each lamp then adds `game colour * lamp colour * falloff` on top. The game's own
painted-in shading stays visible, and lamp light passes through walls.

## Goals
- Where no light reaches: **barely visible cold silhouettes** (shapes readable, no real detail or colour).
- Detail and colour only inside light. Light is blocked by walls and level objects.
- Characters (player, monkeys, enemies) cast shadows from nearby lamps.
- Switched on per area (stage); every other area looks exactly as before.

## Non-goals and anti-goals
- No ray tracing. No light carried by the player yet (possible later if the dark proves unfair).
- Must not: darken the HUD or menus; kill things that are themselves bright (flames, glows, additive effects, eyes,
  pickups' sparkle); let light visibly leak through walls; show lamp shadows popping in after a level starts.

## Constraints
- Enhanced renderer only; Original look untouched.
- At most 32 lamps per area (existing limit). All existing lamp types and flicker animations keep working.
- Performance work is paused, but aim for about 2 ms of GPU time on the user's PC for the whole feature.
- Level geometry comes from the decoded scenery (positions, uvs, textures; no vertex colours).
- No header changes unless unavoidable (full rebuild takes hours).

## Light sources and budget (added 2026-12-06, user)
Decision 2026-12-06 (user): things emit light natively, like modern games' emissive materials, instead of lights being
attached object by object. An **emitter table** (shared by all areas, saved) is keyed to a kind of object (texture
and, where needed, model). Anything drawn with an entry glows by itself every frame: its pixels are exempt from the
darkening, selective glow applies to exactly those pixels, and a real light (or a small rig of lights) is created at
its current position, so it follows moving objects and disappears when they unload. Marking is point and click
("make this emit"), once per kind; candidates (glow sprites, bright additive draws) are suggested. The game's own glow
sprites (lanterns, carousel ring) are entries of the same table. Hand-placed lamps remain for scenery.
Templates: steady glow, candle flicker, pulse, strobe, and the **rotating alarm** (two opposed cone lights turning
around the vertical axis, optional visible beams; follows the model's own spin if the game rotates it; on only while
the alarm is active). Needs checking in the real game (PCSX2): does the game rotate the alarm, how does it show on/off.
Budget: more lights than the 32-lamp limit is normal; nearest to the camera win with fades; wall shadows only for the
nearest few. Risk: a texture shared with non-glowing things; key on texture plus model where needed.

## Approaches
- **A. Shadow images per lamp (chosen).** Each lamp renders the level geometry from its position once; characters get
  live shadows from the nearest 2-3 lamps. Crisp, stable, works for off-screen blockers. Most work.
- **B. Screen-space shadows.** Quick, covers characters, but leaks when the blocker is off screen and shifts as the
  camera turns. Rejected: very visible in a dark level.
- **C. Precomputed light volume.** Nearly free per frame but blurry, bleeds through thin walls, awkward with flicker
  and moving lamps. Rejected.

## Design, in three separately testable steps

### Step 1: darkness, silhouettes, neutral colour
- New per-area settings (area ini, editable live in the F1 panel): darkness on/off, silhouette strength, silhouette
  colour. When on, they replace the world tint/brightness dimming.
- Unlit pixel = faint cold value shaped by the surface normal, so edges and floors stay readable.
- Lit pixel = surface base colour x lamp light.
- Base colour: remove the game's per-vertex lighting from level geometry. Preferred: neutralise vertex colour on the
  game's own level draws, if they can be told apart from characters, effects and HUD. Fallback: use our decoded
  scenery textures where they match the on-screen depth. The builder finds out which is possible first and reports
  it. Painted-in texture shading remains. Strength of the flattening is a setting.
- Self-bright things stay bright (additive/glow draws are excluded from darkening). Sky uses its own brightness.

### Step 2: wall shadows
- Each shadow-casting lamp gets a depth image of the scenery (point: all directions; cone/rectangle: its facing side).
- Rendered when the area loads and again only when that lamp or the geometry changes; flicker changes brightness only.
- Soft edges by filtered sampling; bias tuned to avoid striping on floors.
- The level-start pause waits for these (added to its readiness list).
- Moving lamps (attached to objects) re-render at a capped number per frame.

### Step 3: character shadows
- Per frame, the 2-3 lamps closest to the player (and visible) add character-only shadows, reusing the character
  geometry capture used for sun shadows. Fade in and out when the selection changes.

## Acceptance (user judges in game)
1. Halloween level: away from lamps you see silhouettes only; you can still walk and spot enemies.
2. Behind a wall from a lamp it stays dark.
3. Characters throw shadows that move correctly.
4. Flames, glows and HUD stay bright. Another level looks unchanged.
5. First visible frame of the level already has lamp shadows.

## Left to the builder
Shadow image layout and size, filtering, silhouette formula, how to tag draws, setting names, panel layout.

## My calls, please check
- One setting per area. If one area mixes indoors and outdoors, painted indoor zones come later.
- Only Halloween gets darkness switched on at first; interiors as you name them.
- Lamps come from three sources (see above); you can edit or delete any of them.
