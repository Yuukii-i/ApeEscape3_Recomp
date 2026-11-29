# Scenery Shadows Implementation Plan

> **For agentic workers:** this project's cycle applies (`CLAUDE.md`): Claude writes a task spec in
> `docs/NEXT_TASK.md`, Gemini writes the code, Claude reviews, builds, runs and judges. One task = one build.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the zone's fixed scenery, read from the running game, casts soft sun shadows in Enhanced mode.

**Architecture:** a pure decoder turns guest memory into world-space triangles; a small service runs it on
its own thread and publishes the result; the Vulkan renderer draws it as debug lines and as a sun depth map
sampled by the existing effects pass.

**Tech Stack:** C++20, Vulkan (dynamic rendering), GLSL compiled by glslc, MSVC, CMake.

**Spec:** `docs/superpowers/specs/2026-11-28-scenery-shadows-design.md`. Data format: `docs/ENH_LEVEL_DATA.md`.
Working Python reference (local, game-derived data nearby, never commit): `logs/level/export_obj.py`,
`viffix.py`, `chain_lv.py`.

Paths below are relative to `PS2Recomp/ps2xRuntime/` unless they start with `docs/`, `tools/` or `logs/`.

## Global Constraints

- No edits to existing headers. The only new headers are the ones named here.
- Everything is behind the Enhanced switch. Original mode must look and run exactly as before. Vulkan only.
- Locked 60 at 1080p on the test laptop; added time on the busiest thread under about 1 ms.
- Nothing game-derived is written to the repository. Scenery data lives in memory only.
- Every guest-memory read is bounds-checked: memory may be half loaded or garbage.
- Build with the quiet build (4 workers, idle priority); never while the user is playing.
- Commits: `<type>(<scope>): <summary>`, repo owner identity, no AI attribution.

## Review Focus

1. Zone or level change: previous zone's shadows must vanish at once, never linger or crash.
2. Half-loaded or random memory: decoder returns nothing or less; no crash, hang or huge allocation.
3. Loading screens, menus, movies, title: no scenery, no shadows, no lines, no log spam.
4. Window resize, MSAA change, Enhanced toggled repeatedly: no validation errors, lost lines or leaks.
5. A zone with fixed pieces that move (matrices change every scan): still accepted, no re-upload stutter.

## Files

| File | Responsibility |
|---|---|
| `src/lib/render/rd_scenery_decode.h/.cpp` (new) | Guest memory to triangles. No Vulkan, no runtime includes |
| `src/lib/render/rd_scenery.h/.cpp` (new) | Scanning thread, zone tracking, publishing |
| `src/lib/render/rd_scenery_vk.inc` (new) | GPU buffers, debug lines, sun depth map |
| `shaders/scenery_lines.vert/.frag`, `shaders/scenery_sun.vert` (new) | Debug lines; sun depth |
| `tools/scenery_test.cpp`, `tools/scenery_test.bat` (new, repo root) | Standalone decoder test |
| `src/lib/render/rd_enhance_vk.inc`, `shaders/fx_effects.frag`, `src/lib/ps2_runtime.cpp`, `src/lib/ps2_debug_panel.cpp`, `src/lib/config/ps2x_config.cpp`, `CMakeLists.txt` | Small hooks |

---

### Task SA: decoder and service (no drawing)

**Produces:**

```cpp
// rd_scenery_decode.h
struct RdSceneryPiece {
    uint32_t record = 0;            // guest address of the model record
    float radius = 0.0f;
    std::vector<float> positions;   // x,y,z per vertex, game world space
    std::vector<uint32_t> indices;  // triangle list, into this piece's vertices
};
struct RdScenery {
    std::vector<RdSceneryPiece> pieces;
    uint64_t layoutHash = 0;   // record addresses + model addresses + triangle counts
    uint64_t matrixHash = 0;   // record matrices
    size_t triangleCount() const;
};
bool rdSceneryDecode(const uint8_t *rdram, size_t size, RdScenery &out); // false: no pieces

// rd_scenery.h
void ps2xSceneryTick(const uint8_t *rdram);                              // cheap; call once per present
std::shared_ptr<const RdScenery> ps2xSceneryCurrent(uint64_t &generation); // null: nothing accepted
void ps2xSceneryShutdown();
```

**Decoder values** (from `lodfind_lv.py`, `chain_lv.py`, `viffix.py`, `export_obj.py`):
- Records: every 16 bytes in `0x700000..0x1200000`. Valid when count `+0x40` is 1..6; LOD pointer `+0x3C` is
  16-aligned in `0x700000..0x2000000`; each LOD entry (0x80 bytes) has `0 <= lo < 1e6`, `lo < hi <= 1e7`
  (floats `+0x30/+0x34`), model `+4` in `0x100000..0x2000000`; u32 `+0xFC` in the same range.
- Keep only byte `+0x32 == 1` and radius (float `+0xCC`) `<= 2000`. First LOD only.
- World = `W0*x + W1*y + W2*z + W3`, rows at record `+0x50`, 16 bytes each.
- Tree: root at model `+0x10`; node = data, `type<<24 | children`, child array, extra. Limit depth 12,
  children < 5000, visit once. Each type `0x56` node is ONE batch: `(ptr, chainA, info, chainB)` at data;
  chains 16-aligned, `info & 0xFF != 0`, `info >> 16 == 0`. Do not read following entries.
- DMA tag ids: 3/4 payload at address word, next tag +16; 0 payload at address, end; 1 inline, continue;
  2 inline, then jump; 5 inline, then call; others inline, end. Each tag also contributes its 8 VIF bytes.
- VIF: honour STCYCL, STMASK, STROW, STCOL. **Filling write** (`wl > cl`): only `cl` of every `wl` vectors
  come from the stream. Limit chain length and total vertices so garbage cannot loop or exhaust memory.
- Positions: VU addresses `0x1DC..0x22B` (xyz floats) from chain A.
- Triangles: in chain B each 16-bit two-component unpack to address 3 (low 10 bits) is one group. Trim up to
  3 trailing `(0,0)` pairs. For `j >= 2`, if `x[j] & 0x8000 == 0`: points `x[j-2], x[j-1], x[j]` (`& 0x7FFF`),
  swap the first two when `j` is odd; skip degenerate or missing points.

**Service rules:**
- Runs only while `ps2xEnhanceOn()`. One worker thread, a scan about every second.
- Stage name at `0x649448`; unless it starts with `/stage/`, publish nothing. On a name change, drop the
  published scenery immediately.
- Accept when two consecutive scans have equal `layoutHash`. Publish again (new generation) only when
  `layoutHash` or `matrixHash` differs from the published one.
- Log once per publish of a new layout: `[scenery] stage=%s pieces=%zu triangles=%zu ms=%.1f`.

**Hooks:** `ps2_runtime.cpp` next to `ps2xEnhanceProfileTick` (~line 8946) call `ps2xSceneryTick` (declare via
the new header); call `ps2xSceneryShutdown` on the normal exit path. Add both `.cpp` files to `CMakeLists.txt`
next to `rd_enhance_profile.cpp` (~line 431).

- [ ] **Step 1: write the test.** `tools/scenery_test.cpp` takes a 32 MB RAM dump path, prints
  `pieces=%zu triangles=%zu`; with `--garbage` it decodes a zero buffer and a pseudo-random buffer (fixed
  seed) and prints `garbage ok`. `tools/scenery_test.bat` compiles it with only `rd_scenery_decode.cpp` into
  `build/scenery_test.exe`.
- [ ] **Step 2: implement the decoder; run the test.** Expected exactly:
  `logs/level/castle_a_pcsx2_ram.bin` gives `pieces=26 triangles=28260`;
  `logs/level/beach2_pcsx2_ram.bin` gives `pieces=45 triangles=24962`; `--garbage` gives `garbage ok`.
- [ ] **Step 3: implement the service and hooks.** Quiet build succeeds.
- [ ] **Step 4: run in game** (replays reaching castle and beach, Enhanced on). Expected: one `[scenery]` line
  per zone entered, counts close to Step 2 (explain any difference before going on), `ms` reported, no line at
  title or menus, clean exit.
- [ ] **Step 5: commit** `feat(render): read the zone's fixed scenery from game memory`.

### Task SB: debug view (user checkpoint)

**Consumes:** `ps2xSceneryCurrent`; `enhBuildMatrices(frame, clipFromWorld, inv)` (row-major, to NDC of
`s_vk.enh3dViewport`).

**Produces:** in `rd_scenery_vk.inc` (included by `rd_gfx_vk.cpp` after `rd_enhance_vk.inc`, with forward
declarations placed where `rd_enhance_vk.inc` can call them):
`bool sceneryEnsureBuffers();` uploads on a new generation and retires old buffers only after frames in
flight finish; `void sceneryDrawLines(const float clipFromWorld[16]);` (column-major); `void sceneryDestroy();`.

- Line list built from triangle edges (no wireframe fill mode). No depth test. One bright colour.
- Debug view value 4: `ps2x_config.cpp` ~line 448 accept 1..4; panel combo (~line 2446) add `Scenery`.
- View 4 draws the normal Enhanced picture first, then the lines, inside the 3D viewport only.
- New shaders follow the `fx_effects.frag` custom-command pattern in `CMakeLists.txt` (~line 636).

- [ ] **Step 1: implement.** Quiet build succeeds.
- [ ] **Step 2: run castle and beach, view 4**, screenshots from at least three camera angles each. Expected:
  lines on walls and floor, HUD untouched, no lines at title, menus or movies; Review Focus 1, 3 and 4 tried.
- [ ] **Step 2b: settle which way is up.** In guest memory `+Y` is up (game view matrix, beach and castle), but
  `fx_effects.frag` assumes `-Y` and `enhanced/levels/default.ini` has `sun.dir` y = -0.8. If the lines sit
  correctly, the renderer and memory share one space, so fix the shader's height-fog sign, the sun default and
  any map "up" vector to match before Task SC.
- [ ] **Step 3: commit** `feat(render): scenery debug view`.
- [ ] **Step 4: STOP. The user checks alignment while playing before Task SC.**

### Task SC: sun shadows

**Consumes:** Task SB buffers; `RdEnhanceSettings::sunDir` (towards the sun), `shadows.on/strength/softness`.

**Produces:** `bool sceneryUpdateSunMap(const float camPos[3], const float sunDir[3]);` and
`void scenerySunUniforms(float sunFromWorld[16], float params[4]);` with `params` = (available 0/1, texel
size in map UV, 0, 0). `EnhFxUniforms` gains `float sunFromWorld[16]; float scenery[4];` at the end (update the
`static_assert` and the shader block). Effects descriptor set gains binding 7: `sampler2DShadow`; a valid 1x1
map is bound when scenery is unavailable.

**Values:**
- 4096 x 4096 depth map, orthographic, covering 1000 world units to each side of the camera position, 4000
  units along the sun each way. Up axis: whatever Task SB shows (see its Step 2); do not assume.
- The centre moves only in whole texels in light space. Redraw only when that centre, the sun direction or the
  scenery generation changes.
- Shader: new `sceneryShadow(Surface, vec3 n)`; compare filter over a 5x5 tent, sample spacing
  `mix(0.5, 2.5, uShadow.z)` texels; offset the receiver along `n` by about 1.5 world texels plus a small depth
  bias; outside the map = lit; keep the existing `facing` fade. Result `1 - uShadow.x * occlusion * facing`.
- At the call site (~line 345): scenery shadow when available, otherwise the existing `sunShadow`.
- `shadows.length` still applies only to the screen-space fallback.

- [ ] **Step 1: implement.** Quiet build succeeds.
- [ ] **Step 2: measure.** Same replay spot, back to back, shadows off then on: frame time and the busiest
  thread within budget.
- [ ] **Step 3: pictures** at fixed castle and beach spots, off and on, using a settings folder that turns
  shadows on (`PS2X_ENH_DIR`; never edit the user's `castle_a.ini`). Expected: shadows from scenery,
  including behind the camera; no stripes on lit floors; steady while turning (video or consecutive frames).
- [ ] **Step 4: Original-mode check** at the same spots: no visible difference.
- [ ] **Step 5: user judges. Then commit** `feat(render): sun shadows from level scenery`, push branch, open PR.

### Task SD: hide the game's drawn shadow overlays (after SC; needs its own task spec)

**Rule (user requirement):** overlays are skipped ONLY while all of these hold: Enhanced is on, our scenery
shadows are enabled with strength above 0, and scenery for the current zone is available. In every other case,
Original mode included, the game draws exactly what it always draws. The decision is re-evaluated every frame,
so switching modes restores them at once.

- Skip the draw of the identified piece; never change the game's data in memory.
- Which pieces (settled 2026-11-28): models whose name strings contain `kage` (shadow), e.g. `f_sea_kage01`. Beach: 3
  models; castle: none (its shadows are painted in). This replaces the earlier "floats above a surface" guess and the
  per-zone confirmation; a "Keep game's drawn shadows" switch covers comparison and wrong matches.
- Skip point: the guest model draw 0x003B45E8, by model address.
- Character blob shadows stay until characters cast shadows.
- Checks: Original unchanged at fixed spots; toggle Enhanced repeatedly; shadows off with Enhanced on keeps
  the game's shadows; zone change.
