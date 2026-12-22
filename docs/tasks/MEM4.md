# Task MEM4 - let the 3D frame ring buffers shrink back (RAM fix)

Implement this now. FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`. NO header changes. DO NOT build, DO NOT run the game, no git. Mark changed lines `// FIX-MEM4`.

## Ground truth (memory probe, log play_1220_2358)
- About 1 GB of RAM is the 3D frame ring: 24 slots (`kRdSlotCount`, rd_view.cpp:841) plus 2 build frames (`SceneState::bufs[2]`, vu1_func.inc:1077).
- CPU vectors (`rdVerts`/`rdIndices`/`rdBatches`) move between the build frame (vu1_func.inc), the ring slots (rd_view.cpp:2658-2660 swap) and the per-slot upload copies (`g_rdGpu.pendingVerts/pendingIndices`, rd_view.cpp:3846-3847 swap). Every vector grows to the PEAK scene size and never shrinks: rdVerts 328 MB in 46 vectors, rdIndices 66 MB, rdBatches 68 MB.
- The per-slot GPU buffers in `uploadRdSlot` (rd_view.cpp:1799-1816) grow x2 and never shrink. They are host-visible Vulkan buffers, one copy per frame in flight: 545 MB in 102 buffers.

## Switch
Add one cached env switch in each file: `PS2X_RING_SHRINK` (default ON; `0` = old behaviour exactly). Read it once with a static lambda, like the other `std::getenv` switches.

## A. CPU vectors (vu1_func.inc)
1. Lines 2526-2528: replace the "max ever" high-water with a decaying peak, `hw = std::max(size, hw - hw / 128)`, for hwVerts, hwIdx and hwBatches. Keep the old max when the switch is off.
2. `SceneFrame::clear()` lines 1048-1050: for each of the 3 vectors, when the switch is on and `capacity() > 2*hw + floor`, shrink it.
   - Shrink means: replace it with a fresh vector (`std::vector<T>().swap(v)`), then `reserve(hw + hw/8)`.
   - Floors: 65536 vertices, 131072 indices, 4096 batches.
   - Otherwise keep the existing reserve-to-high-water logic.
   - Count the shrinks in a static counter `g_mem4CpuShrinks`.

## B. GPU slot buffers (rd_view.cpp)
1. Add `size_t peakVerts = 0, peakIdx = 0;` to `struct RdGpuSlot` (rd_view.cpp:1005; it is in the .cpp, not a header).
2. In `uploadRdSlot`, before the grow checks at line 1799 (switch on): update `peakVerts = max(nv, peakVerts - peakVerts/128)` and the same for peakIdx with nIdx.
   - Growth: when growing, use `max(nv + nv/4, 4096)` for verts and `max(nIdx + nIdx/4, 8192)` for indices instead of x2.
   - Shrink: also recreate (the same free + create path, setting `rebindVao = true`) when `vboCapVerts > 2*peakVerts + 16384`, sized to `peakVerts + peakVerts/4` (never below nv). The same for the index buffer with the `+ 32768` slack.
   - Count these recreations in a static `g_mem4GpuShrinks`.
3. Check in `rd_gfx_vk.cpp` (read only, do not edit) that `freeVertexBuffer`/`freeIndexBuffer` delay the real destroy until the GPU is done with the frame (the grow path already frees mid-frame). Report the function and line. If they do NOT defer, do not add the GPU shrink: grow +25% only, and say so in the report.
4. Log once every 30 s (wall clock, only when the env `PS2X_MEM_LOG=1`) from `uploadRdSlot`: `[mem] ring: cpuShrinks=%llu gpuShrinks=%llu gpuCapMB=%.1f`. gpuCapMB is the sum over the 24 slots of `vboCapVerts*sizeof(RdVert) + eboCapIndices*4`, in MB. Read `g_mem4CpuShrinks` through an `extern` declaration in rd_view.cpp, defined non-static in vu1_func.inc.

## Acceptance
- With PS2X_RING_SHRINK=0 the code paths are exactly the old ones.
- Nothing changes in what is drawn: the vectors' contents are untouched; only their capacity changes, and always when they are empty (in clear) or before an upload overwrites them.
- Only the 2 named files are edited.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MEM4`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MEM4 FINISHED ===` (or `=== TASK MEM4 BLOCKED ===`) on its own line.
