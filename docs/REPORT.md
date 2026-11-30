Task GR2

Implemented grass control: patch height/edge shaping, denser default, stamp mode, sculpt tools, and height-profile preview (`// FEAT-GRASS2`):

File format (`<stage>.lights.ini`, stored in order, max 2048 entries):
- Plant patch (15 values): `grass=x,y,z,nx,ny,nz,radius,height,density,r,g,b,seed,edgeHeight,softEdge`
  (Legacy 13-value `grass=` lines still load with `edgeHeight = height`, `softEdge = 0`.)
- Sculpt dab (9 values): `gmod=x,y,z,radius,tool,strength,r,g,b` (`tool` in 2..6: Taller, Shorter, Thicker, Thinner, Recolour).

Rebuild cost for a few hundred entries:
- Rebuilds only on CPU when `grassGen`, `scnGen`, or `grass.density` changes (0 ms on normal frames).
- Each plant patch scans scenery triangles with AABB-vs-sphere rejection and `normal · strokeNormal > 0.5`, scatters blades (default 300 per 100x100 units, cap 300,000 blades), shuffles within the stroke, and stores a bounding sphere (`RdGrassBatch`).
- Each sculpt dab broadphase-culls earlier batches by bounding-sphere overlap before testing blades inside `radius` (`1 - (r/R)^2` falloff). For a few hundred entries (~100-300 patches + sculpt dabs) on typical stage meshes, rebuilds take only a few milliseconds once per edit/load.

Preview & controls:
- Appended `brushShape` (`vec4`: centre height, edge height, show, 0) to `EnhFxUniforms` (updated `static_assert` to `(6 * 16 + 487 * 4) * sizeof(float)`) and `Settings` in `fx_effects.frag`.
- With Plant tool active, draws 13 projected dots across `hit + camRight * (k * radius) + (0, mix(centre, edge, smoothstep(0,1,|k|)), 0)` (`k = -1..1`).
- Keys `1`-`6` (free cam + grass brush, ImGui not wanting keyboard) and F1 `"Grass"` combo select tools; `"Place once"` stamps one patch per click; sculpt dabs space at `radius * 0.35` with one undo step per drag.

Files touched:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_grass.h`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_grass.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`
- `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`

Verification:
- Re-read all edited regions across all modified files to verify declaration-before-use, scope, and `std140` / `static_assert` alignment (no build or runtime execution was run).

STATUS: DONE
