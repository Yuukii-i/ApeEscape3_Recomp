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

### Step 0 (user test, no build): attach feature and selective glow in Halloween with dark.on=1. Fix first if broken.

### T112: measure the game's glow sprites
Log-only probe in Halloween: per additive 3D draw count, size on screen, texture id, whether stable in world position
over time. Output feeds the automatic-light task. PCSX2 check in parallel (what draws them, is there a light list).

### T113: automatic lights and light budget
Detect stable glow sprites, create lamps (colour, radius from sprite), remember and save per area, nearest-N budget with
fades across all three sources. Verify: carousel ring lights the floor; lights stay when the sprite is off screen.

### T114: neutral base colour on level surfaces
Uses T111's finding: neutralise vertex colour on level draws, else decoded scenery textures at matching depth.
Produces: `dark.flatten` (0..1, 1). Verify: painted daytime shading gone near lamps; characters and effects unchanged.

### T115: lamp wall shadows
Per-lamp scenery depth images (point = all directions, cone/rect = facing side), rebuilt on area load or lamp edit.
Produces: `dark.shadows` (1); added to the level-start readiness list (ps2xLevelHoldQueryReady).
Verify: behind a wall stays dark; no striping; first visible frame has shadows.

### T116: character shadows
Character-only depth for the 2-3 nearest visible lamps each frame, faded on selection change.
Produces: `dark.charlamps` (3). Verify: characters throw moving shadows; no popping.
