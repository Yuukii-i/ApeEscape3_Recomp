Task T197

Implemented `PROBE-T197` and `FIX-T197` in `.cpp` files only (no headers, no CMake, no build/run/commit, keeping all T195/T196/T196b code intact):

1. **Item 1 (`PROBE-T197`) — `PS2X_DOF_ZLOG=1` 3D depth & vertex probe (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)**:
   - Added `s_dofZLogOn` (`PS2X_DOF_ZLOG=1`), `Dof3dBest`, and `noteDof3dBest(...)` to track the 3D batch with the most vertices drawn in each DoF frame (`frameHasDofComposite`) across all three 3D draw paths (`fg10Replay` at `rd_view.cpp:9196`, `stateCacheOn` merged/unmerged at `rd_view.cpp:9704`/`9839`, and the non-`stateCacheOn` path at `rd_view.cpp:10520`).
   - After `draw2dUntil(0u, true)` (`rd_view.cpp:11303`), for the first 3 DoF frames and every 120th DoF frame (capped at 40 lines), logs `[dof3d]` with `uVpA`, `uVpB`, `uFlip` (`g_rdGpu.flip`), `uZBias`, `vpScaleZ`/`vpOffsetZ` (`g_rdGpu.vpScaleZ`/`vpOffsetZ`), and 3 sample vertices (`first`, `first + count/2`, `first + count - 1`) with `aPos (x,y,z,w)` and resulting depth `((aPos.z * uFlip.z - uZBias * aPos.w) + aPos.w) * 0.5 / aPos.w` (matching `PS2Recomp/ps2xRuntime/shaders/rd.vert:74-82`).
   - **Where `aPos.z`/`w` come from and relation to guest GS Z**:
     - For `uMode2d == 0` (3D path), `PS2Recomp/ps2xRuntime/shaders/rd.vert:34-36,74-82` notes that the direct 3D path receives clip-space `(x, y, z, w)` in `aPos` (before VU1 ftoi4/GS viewport conversion), and computes `gl_Position.z = ((aPos.z * uFlip.z - uZBias * aPos.w) + aPos.w) * 0.5`, i.e. depth `d = 0.5 * (aPos.z * uFlip.z / aPos.w - uZBias + 1.0)`.
     - By contrast, the 2D path (`uMode2d == 2`, `rd.vert:54-56` and `gs_frontend.cpp:7766-7767`) puts guest `v.z` in `aPos.z` with `aPos.w = 1.0` and maps it via `rdGsZToDepth` (`rd_view.cpp:545-551`) using `g_rdGpu.vpScaleZ` and `g_rdGpu.vpOffsetZ`. (The VU1 direct 3D vertex submission path itself was not inspected within the 25-call budget.)

2. **Item 2 (`FIX-T197` / `PROBE-T197`) — Skip unused `kDofComposite` texture decode/upload (`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`)**:
   - In `GS::queueDraw` (`gs_frontend.cpp:7821`), when `rdDofNativeOn()` and `dofType == 3u` (`kDofComposite`, which has `tex0` `tbp0=0x2A00`, `tw=10`, `th=10`, 1024x1024, and is skipped by `draw2dUntil` in `rd_view.cpp:8785-8798`), `kDofComposite` previously entered the `else` branch at `gs_frontend.cpp:7756` and called `ps2xRdNoteDraw(texSerial, rawTex0, rawTexa, m_localMemoryStorage, ps2xRdActiveClut())` (`gs_frontend.cpp:7830`) with a unique `texSerial` per sprite strip.
   - Added `skipDofTex = rdDofNativeOn() && (dofType == 3u)` to skip `texSerial` allocation and `ps2xRdNoteDraw` for `kDofComposite` batches, and added `[dofcost]` logging every 300 frames (`g_hostPresentSeq`) reporting `skipped=ps2xRdNoteDraw(kDofComposite_tbp0x2A00_1024x1024)`, `skipped_calls`, and `after_us_per_frame`.

3. **Modified files**:
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
   - `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
   - `docs/REPORT.md`

STATUS: DONE