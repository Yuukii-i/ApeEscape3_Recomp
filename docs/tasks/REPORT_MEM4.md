Task MEM4

## Summary of Changes

### Switch
- Added cached `PS2X_RING_SHRINK` switch (`ringShrinkOn()`, default ON; `0` = old behaviour) in both `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc` and `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`.

### A. CPU Vectors (`PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc`)
- Defined non-static `std::atomic<uint64_t> g_mem4CpuShrinks{0};` at global scope.
- Updated `hwVerts`, `hwIdx`, and `hwBatches` updates to use decaying peak `std::max(size, hw - hw / 128u)` when `ringShrinkOn()` is true, preserving old max behaviour when off.
- Updated `SceneFrame::clear()` via `mem4ShrinkOrReserve` to swap in a fresh vector and `reserve(hw + hw / 8u)` (incrementing `g_mem4CpuShrinks`) when `capacity() > 2u * hw + floorCap` (floors: 65536 vertices, 131072 indices, 4096 batches), otherwise reserving to `hw + hw / 8u` when `hw > capacity()`.

### B. GPU Slot Buffers (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)
- Verified in `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` (read-only) that `freeVertexBuffer` (line 4092) and `freeIndexBuffer` (line 4110) call `freeDynBuffer` (line 2274), which defers buffer/memory destruction when `s_vk.frameActive` is true by pushing to `s_vk.garbageBuffers[s_vk.curFrame]`, and `beginFrame` (line 3179) calls `flushGarbage(frameIdx)` (line 2298) after the frame fence completes.
- Added `size_t peakVerts = 0, peakIdx = 0;` to `struct RdGpuSlot`.
- In `uploadRdSlot`, when `ringShrinkOn()` is true:
  - Updates `peakVerts = std::max(nv, slot.peakVerts - slot.peakVerts / 128u)` and `peakIdx = std::max(nIdx, slot.peakIdx - slot.peakIdx / 128u)`.
  - Uses +25% growth (`std::max<size_t>(nv + nv / 4u, 4096u)` and `std::max<size_t>(nIdx + nIdx / 4u, 8192u)`) instead of x2.
  - Shrinks (free + recreate + `rebindVao = true`, incrementing `g_mem4GpuShrinks`) when `vboCapVerts > 2u * slot.peakVerts + 16384u` (sized to `std::max(nv, slot.peakVerts + slot.peakVerts / 4u)`) or `eboCapIndices > 2u * slot.peakIdx + 32768u` (sized to `std::max(nIdx, slot.peakIdx + slot.peakIdx / 4u)`).
- Added 30-second wall-clock logging gated by `PS2X_MEM_LOG=1` in `uploadRdSlot` via `ps2xSafeLog`: `[mem] ring: cpuShrinks=%llu gpuShrinks=%llu gpuCapMB=%.1f`.

## Verification
- Not built or run (per task instructions: no terminal/shell commands, no build, no game run).

STATUS: DONE
