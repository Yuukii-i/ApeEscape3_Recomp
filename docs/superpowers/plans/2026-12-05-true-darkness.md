# True Darkness Implementation Plan

> Execution method (set by the repo owner): each task is a spec in docs/NEXT_TASK.md, coded by Gemini via headless
> `agy -p`, built and reviewed by Claude, judged in game by the user (see CLAUDE.md). One task = one build.

**Goal:** dark areas where unlit places are faint silhouettes and detail comes only from lamps that walls block.
**Architecture:** a per-area darkness mode in the enhanced effects pass; per-lamp scenery depth images for walls;
per-frame character depth for the nearest lamps.
**Tech stack:** C++ / Vulkan / GLSL in PS2Recomp/ps2xRuntime (render/, shaders/).
**Spec:** docs/superpowers/specs/2026-12-05-true-darkness-design.md

## Global constraints
- Darkness off (default) must look exactly as today. Original renderer untouched. HUD and menus never darkened.
- At most 32 lamps; all lamp types and flicker keep working. Aim ~2 ms GPU for the whole feature.
- No ray tracing, no player light yet. Lamps come from placing, attaching to objects, and detected glow sprites.
- rd_enhance.h is included only by render/*.cpp (checked 2026-12-05): editing it is allowed; no other headers.

## Review focus
1. Flames/glows/additive effects and eyes turning dark: they must stay bright.
2. HUD, menus, fades and transitions darkened by mistake.
3. Another level changing when darkness is off.
4. Light leaking through walls or floor striping (shadow bias).
5. First frame after level start showing the area without lamp shadows.

### T111: darkness mode, silhouettes, self-bright stays bright
Files: rd_enhance.h, rd_enhance_profile.cpp, rd_enhance_vk.inc, shaders/fx_effects.frag, ps2_debug_panel.cpp.
Produces: settings `dark.on` (0), `dark.strength` (silhouette level, 0.06), `dark.color` (0.35,0.45,0.8),
`dark.keepbright` (1.0). Report states how level draws can be told apart (input to T112).
Verify: build EXIT 0; user: Halloween away from lamps shows silhouettes; flames and HUD bright; dark.on=0 unchanged.

### T112: click-to-identify and glow measurement
F1 "Emitter pick": click an object in the game view, get its texture content hash, model/record if known, blend mode,
screen size, world position, how many draws share that texture. Periodic log of additive 3D draws grouped by texture
(count, size, stability). Parallel: PCSX2 check of the monkey alarm (does the game rotate it, how on/off shows).
Verify: clicking an alarm, lantern, button, gadget gives stable ids; shared-texture risk is visible.

### T113: explicit tool modes
One active tool (None default, Lamps, Fog brush, Grass brush, Beam draft, Emitter pick); clicks do nothing in None.

### T115: emitter table, steady glow, budget
Table keyed by texture (+ model), saved shared across areas; "make this emit" from the pick result. Emitting draws are
exempt from darkening, get selective glow on exactly their pixels, and create a light at their current position.
Budget across all lights: nearest first, fades. Verify: lantern/carousel ring lights the floor; follows moving objects;
vanishes with the object.

### T116: light rig templates
Templates per entry: steady, candle flicker, pulse, strobe, rotating alarm (two opposed cones turning, optional beams,
on only while the alarm is active). Adds a rotate animation to the lamp rig. Verify: monkey alarm sweeps the room.

### T117: neutral base colour on level surfaces
Uses T111's finding: neutralise vertex colour on level draws, else decoded scenery textures at matching depth.
Produces: `dark.flatten` (0..1, 1). Verify: painted daytime shading gone near lamps; characters and effects unchanged.

### T118: lamp wall shadows
Per-lamp scenery depth images (point = all directions, cone/rect = facing side), rebuilt on area load or lamp edit.
Produces: `dark.shadows` (1); added to the level-start readiness list (ps2xLevelHoldQueryReady).
Verify: behind a wall stays dark; no striping; first visible frame has shadows.

### T119: character shadows
Character-only depth for the 2-3 nearest visible lamps each frame, faded on selection change.
Produces: `dark.charlamps` (3). Verify: characters throw moving shadows; no popping.
