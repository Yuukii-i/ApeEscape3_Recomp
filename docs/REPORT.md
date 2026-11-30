Task GL12

## Changes (`// FEAT-GRASSPUSH`)
1. **Pushers (`rd_scenery.h`, `rd_scenery.cpp`)**:
   - Added `RdGrassPusher` (`x, y, z, radius, isPlayer`) and thread-safe `ps2xSceneryGrassPushers(RdGrassPusher *out, size_t max)` (up to 64).
   - Populated in `ps2xSceneryTick` for actors whose record name at `rdram + a.record` starts with `"pl_"`, `"ape_"`, or `"zak_"` and whose translation `W[3]` is not `(0, 0, 0)`.
   - Cleared alongside actor bubbles in `clearActorBubbles()`.
2. **CPU Push Field Simulation (`rd_grass.h`, `rd_grass.cpp`)**:
   - Added `RdGrassPushCell`, `kRdGrassPushGridSize = 128`, `kRdGrassPushCellSize = 3.0f`, and `ps2xGrassStepPushField(...)`.
   - Centres a 128×128×3-unit grid on the `isPlayer` pusher nearest the camera (else the camera), snapped to whole cells, shifting contents on movement and resetting on jumps > 64 cells or when the grass field is empty.
   - Runs fixed `1/60` s steps (max 4 per frame): pushers within `R = max(radius * reach, 6)` approach target `disp = unit(cell - pusher) * w * strength`, `flat = clamp(w * strength, 0, 1)` (`w = 1 - (d/R)^2`, factor `1 - exp(-20*dt)`), zeroing velocity and recording `y = p.y` while skipping active cells whose `y < p.y - 6`. Unpushed cells return via damped spring (`omega = 2*pi*speed`, `zeta = 1 - 0.8*wobble`).
   - Logs `[grass] pushers=%zu` at most once per second when the count changes.
3. **GPU Upload & Shader (`rd_enhance_vk.inc`, `shaders/grass.vert`)**:
   - Added `pushGrid` (`originX, originZ, cellSize, enabled`) to `GrassUniforms` (updated `static_assert`) and `uGrass`.
   - Added per-frame host storage buffer `GrassFrameBuf::pushBuf` (`VK_BUFFER_USAGE_STORAGE_BUFFER_BIT`), destroyed in `enhDestroyGrass`, and bound at `set = 0, binding = 1` (`VK_SHADER_STAGE_VERTEX_BIT`) in `s_grass.descSetLayout` / `s_grass.descPool` (shared by both colour and mask passes and their MSAA variants).
   - In `shaders/grass.vert`: added `samplePushField` (bilinear sample at root with `(cell.y - root.y)` in `[-10, 6]` and 8-cell edge fade), applied `lat += vec3(disp.x, 0, disp.y) * h * t * t` and `vert *= 1 - 0.6 * flat` in `bladeCenter`, and scaled `windVec` and `flutterVec` by `1 - 0.7 * flat`.
4. **Settings & UI (`rd_enhance.h`, `rd_enhance_profile.cpp`, `ps2_debug_panel.cpp`)**:
   - Added `pushStrength = 1.0f`, `pushReach = 1.3f`, `pushSpeed = 2.0f`, `pushWobble = 0.8f` to `RdEnhanceSettings::Grass`.
   - Added `SETTING_FIELD` entries `grass.pushstrength`, `grass.pushreach`, `grass.pushspeed`, `grass.pushwobble`.
   - Added `"Character push"` tree node with sliders (`0..2`, `0.5..3`, `0.5..5`, `0..1`) and unique ImGui IDs in the F1 Grass section.

## Verification
- Code review only (no build or game run per task instructions). Checked all types, struct layouts (`static_assert`), descriptor bindings, and signatures across the modified headers, C++ sources, and `grass.vert`.

STATUS: DONE
