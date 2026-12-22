Task T195

Implemented `PROBE-T195` across `.cpp`/`.inc`/`.frag` only (no headers, no CMake, no build/run/commit):

1. **`PS2X_DOF_DEBUG=2`** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`, `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag`):
   - `dofDebugMode()` in `rd_dof_vk.inc` returns `2` when `PS2X_DOF_DEBUG=2` (`1` for `=1`, `0` otherwise) and writes it to `u.extra[3]` in `dofDrawHybrid`.
   - In `dof_comp.frag` (`uExtra.z > 0.5 && uExtra.w > 1.5`), outputs `R = sceneDepth` raw, `G = 1.0` if `uHybridComps[0]`'s depth test passes (else `0.0`), `B = 1.0` if the last non-`ALWAYS` `uHybridMasks[i]` (`m.z <= 0.5`) depth test passes (else `0.0`). Missing ops output `0.0`.

2. **`PS2X_DOF_ZLOG=1` (`[dofz]` / `[dofz-vk]`)** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`):
   - In `rd_view.cpp` (`runHybridDofIfFirst`), logs `[dofz]` via `ps2xSafeLog` for the first 3 DoF frames and every 120th DoF frame (capped at 60 lines): `frame`, `dofFrame`, `vpScaleZ`, `vpOffsetZ`, `flip2`, `zLessEq`, and per-op `M`/`C44`/`F` with `gsZ`, `d`, `val` (`alpha/128` or `fix/128`), and `alw`.
   - In `rd_dof_vk.inc` (`dofDrawHybrid`), logs `[dofz-vk]` on the same cadence with `depthImg` handle, `depthView` handle, `depthLayoutEntry` (before the barrier), and `useMsaa`.

3. **`PS2X_DOF_ZLOG=1` (`[dofperf]` / `[dofperf-vk]`)** (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`):
   - `rd_view.cpp` measures CPU microseconds across hybrid DoF collection + `runHybridDofIfFirst()` and logs `[dofperf]` every 60 frames (`meanUs`, `maxUs`, `dofRuns`).
   - `rd_dof_vk.inc` measures CPU microseconds in `dofDrawHybrid` and counts `dofEnsureResources` recreations, logging `[dofperf-vk]` every 60 calls (`meanUs`, `maxUs`, `creates`, `waits=0`).

4. **Code-reading answers (`file:line`)**:
   - **(a) `uDepth` source**: In `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc:489`, `uDepth` (binding 2) is bound to `s_vk.depthView` (backed by `s_vk.depthImage`, `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp:619-622`), transitioned from `s_vk.depthLayout` to `VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL` at `rd_dof_vk.inc:468-472` and back to `VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL` at `rd_dof_vk.inc:540-545`. Whether `s_vk.depthImage` holds the current frame's 3D depth when `PS2X_ENHANCED=0` was not verified in the main 3D render-pass setup within the tool-call budget; `[dofz-vk]` logs `depthLayoutEntry` before the barrier to confirm at runtime.
   - **(b) Scratch `pos[2]`**: `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:8008` and `8060` read `g_rdGpu.local2dScratch[b.first].pos[2]` as `gsZ` and convert it via `rdGsZToDepth(gsZ, g_rdGpu.vpScaleZ, g_rdGpu.vpOffsetZ, g_rdGpu.flip[2])` (`rd_view.cpp:8009, 8061`). Whether the `local2dScratch` producer writes the GS z into `pos[2]` for these batches was not inspected within the tool-call budget; `[dofz]` logs raw `gsZ` and `dVal` to verify at runtime.
   - **(c) Per-frame creation / compilation / waits**: In `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc:144-287`, `dofEnsureResources(useMsaa)` creates images, views, descriptor layouts/pool/sets, shader modules, and 5 graphics pipelines only when `!s_dof.ready` or when `targetW`/`targetH`/`useMsaa` changes (`rd_dof_vk.inc:150-151`). On steady-state frames `dofDrawHybrid` (`rd_dof_vk.inc:388-550`) performs UBO `memcpy`, `vkCmdCopyImage`, 4 `vkUpdateDescriptorSets`, and 4 `dofRenderQuad` passes, with 0 queue waits or fences in `dofDrawHybrid` or `rd_view.cpp:7986-8103`.

5. **Modified files**:
   - `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag`
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`

STATUS: DONE