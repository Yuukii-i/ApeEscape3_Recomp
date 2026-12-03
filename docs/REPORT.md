Task T43

Summary:
Removed the T42 height-field bay simulation and replaced it with a background-thread Eikonal (Fast Marching) arrival-time, smoothed travel-direction, and shelter field (`512x512` `RGBA16F`) driving forward-travelling guided bay waves, asymmetric beach swash, synchronized foam/wet-sand phases, and a per-zone still-water mode (`water.mode`).

Changes:
- Removed T42 bay simulation:
  - Removed `PS2X_WATER_BAY_FRAG_SPV` custom command, shader target dependency, and `POST_BUILD` copy from `CMakeLists.txt` (note: `del` on `PS2Recomp/ps2xRuntime/shaders/water_bay.frag` returned `Access is denied` in the sandbox, though it is no longer referenced or built).
  - Removed all `bay*` Vulkan images, pipelines, descriptor sets/layouts/pools, pass execution, and `uBaySim` shader references from `rd_water_vk.inc`, `water_mesh.vert`, and `water_surf.frag`.
  - Removed `water.sim`, `water.simheight`, `water.simreflect`, and `water.crash` from `rd_enhance.h`, `rd_enhance_profile.cpp`, and `ps2_debug_panel.cpp`.
- Eikonal Arrival-Time Field (`PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`, `// FEAT-T43`):
  - Added `512x512` `VK_FORMAT_R16G16B16A16_SFLOAT` `arrivalImg` / `arrivalView` / `arrivalStaging` (bound at `binding = 17` as `uArrivalMap` with `VERTEX_BIT | FRAGMENT_BIT`).
  - Inside `obstWorkerLoop` (rebuilt on map, obstacle/shape, or `winddir` change), solved the 2D Eikonal equation via Fast Marching from upwind plane-wave seeds in `water.winddir`, using depth-dependent wave speed `clamp(sqrt(98.1 * depth) * 4.5, 4.0, 32.0)` and blocking land, geometry piercing the surface, and user rock shapes.
  - Extrapolated arrival times into shoreline edges, computed normalized travel direction from `grad(T)` with seam damping where opposing fronts meet, combined with obstacle energy/calm masks into `shelter` (`0..1`), smoothed all channels (`T`, `dirX`, `dirZ`, `shelter`), and packed into `arrivalBufs` (`RGBA16F`).
- Guided Waves, Swash & Still Water (`PS2Recomp/ps2xRuntime/shaders/water_mesh.vert`, `water_surf.frag`, `// FEAT-T43`):
  - Cross-faded far open-sea analytic waves over `340` units (`smoothstep(80.0, 420.0, edgeDist)`, `>= 300` units) into guided forward-moving bay waves driven by `phase = (time * shorespeed - arrival) / rhythm` with steeper front faces, uneven groups, shoaling, and `depth * 0.4` ankle-deep clamping.
  - Added asymmetric beach swash (`~35%` fast rise, `~65%` slow drain, `>= 0` so the lagoon floor never drains) scaled by `water.runup`, and synced `shoreBreakerCover` and wet-sand `pSc` to the same guided phase.
  - Kept short chop and detail normals active into shallows (smooth depth fade via `smoothstep(0.15, 3.5, waterDepth)`).
  - Implemented `water.mode` (`0` = sea with waves, `1` = still water with no travelling waves/swash and only light chop + character ripples).
- Settings & Debug Views (`rd_enhance.h`, `rd_enhance_profile.cpp`, `rd_gfx_vk.cpp`, `ps2_debug_panel.cpp`):
  - Added `water.shorespeed` (`0..3`, default `1.0`) and `water.mode` (`0..1`, default `0`) `SETTING_FIELD` + F1 controls.
  - Added `"Arrival time"` (mode `7`) and `"Shelter"` (mode `8`) to `"Water show"` (updated clamps to `0..8`).

Verification:
- Verified all T42 references removed (except `water_bay.frag` file deletion blocked by sandbox) and all `FEAT-T43` symbols, bindings (`0..17`), stage flags, formats (`VK_FORMAT_R16G16B16A16_SFLOAT`), layout transitions, std140 layout, and destroy paths via `Select-String`.
- Did not build or run the game per task constraints.

STATUS: DONE
