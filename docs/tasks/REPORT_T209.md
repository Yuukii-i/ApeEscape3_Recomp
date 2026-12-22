Task T209

Implemented `// PROBE-T209` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:

- Declared `GetTickCount64` at file scope under `#ifdef _WIN32` (line 11), matching `gs_frontend.cpp`.
- Added frame-local vertex counter `uint64_t vertsThisFrame = 0ull;` at frame start (line 7233) alongside the existing `draws2dThisFrame` (line 7231) and `drawn3dThisFrame` (line 7232) counters.
- Incremented `vertsThisFrame` (`prims` logs total vertices issued this frame across 3D and 2D batches) at the exact lines where the existing batch counters are incremented:
  - 2D batches (`draws2dThisFrame`, `vertsThisFrame += totalCount`):
    - `emit2dBatch` swirl-mask path: lines 8560-8561
    - `emit2dBatch` main path: lines 8885-8886
  - 3D batches (`drawn3dThisFrame`, `vertsThisFrame += rec.count` / `batch.count`):
    - `fg10Replay` path: lines 9536-9537
    - `stateCacheOn` merged (`canMerge`) path: lines 10048-10049
    - `stateCacheOn` non-merged path: lines 10187-10188
    - non-`stateCacheOn` path: lines 10872-10873
- Updated the T207 `[big2d-end]` block (lines 11393-11407) to:
  - Print for every frame when `s_big2dLog` is enabled (`PS2X_RD_BIG2D=1`), including when `big2dFrameLines == 0`, capped at 6000 lines per run (`s_big2dEndLines < 6000u`).
  - Log `abs=%llu` (`GetTickCount64()` on `_WIN32`, `0ull` otherwise), `n3d=%u` (`drawn3dThisFrame`), `n2d=%u` (`draws2dThisFrame`), and `prims=%u` (`vertsThisFrame`, total vertices).
- Kept T207 `[big2d]` lines unchanged; no headers or CMake files touched; no build, game run, or commit performed.

STATUS: DONE
