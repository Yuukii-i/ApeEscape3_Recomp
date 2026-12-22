Task T196b

Implemented `FIX-T196b` and `PROBE-T196b` across `.cpp`/`.inc`/`.frag` only (no headers, no CMake, no build/run/commit, keeping all T195/T196 code intact):

1. **Item 1 (`FIX-T196b`) — Skip DoF batch framebuffer snapshots (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`)**:
   - In the `rd81SnapOn()` block (`gs_frontend.cpp:4683`), before `rtt0PageRange` / `fbOverlap` / `ps2xRdIsFbFeedback` / `computeBatchBbox` / `ps2xRdNoteSnapshot`, added a check for `rdDofNativeOn()` and `(rdClassifyDofBatch(b.prim, b.tex0, b.frame, b.alpha, b.test, displayFbp, dofPriv1, dofPriv2) != 0u) || rdIsDofSkipBatch(...)`.
   - When true, skips the snapshot work, increments `static uint64_t s_dofSnapSkipped`, and logs `[dofsnap] skipped=%llu` once every 300 frames (keyed by `g_hostPresentSeq`).

2. **Item 2 (`PROBE-T196b`) — High-precision near-1.0 depth debug mode `PS2X_DOF_DEBUG=3` (`rd_dof_vk.inc`, `dof_comp.frag`)**:
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc:383`: Extended `dofDebugMode()` to return `3` when `PS2X_DOF_DEBUG` starts with `'3'`, passing `3.0f` via `u.extra[3]`.
   - `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag:104-115`: Added `uExtra.w > 2.5` branch in the hybrid DoF path outputting `R = clamp((sceneDepth - 0.90) * 10.0, 0.0, 1.0)`, `G = clamp((sceneDepth - 0.99) * 100.0, 0.0, 1.0)`, `B = clamp((sceneDepth - 0.999) * 1000.0, 0.0, 1.0)`, `A = sharp.a`.

3. **Modified files**:
   - `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_dof_vk.inc`
   - `PS2Recomp/ps2xRuntime/shaders/dof_comp.frag`

STATUS: DONE
