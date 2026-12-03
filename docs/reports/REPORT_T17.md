Task T17

Summary:
Fixed the remaining unresolved external `rdgfx_vk::(anonymous namespace)::waterCopyShoreGrid(float*, unsigned&, std::vector<float>&)` by moving its definition back inside the anonymous `namespace { ... }` block in `rd_water_vk.inc`.

Changes:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc`:
  - Moved `bool waterCopyShoreGrid(float outBounds[4], uint32_t &outSize, std::vector<float> &outDist)` above `} // namespace` (alongside `waterGetCausticsInfo`) so its linkage matches the anonymous-namespace declaration in `rd_gfx_vk.cpp` (~line 880).

Audit:
- Checked all functions declared in the anonymous-namespace blocks of `rd_gfx_vk.cpp` (~lines 875-881 and ~4456-4484) across `rd_enhance_vk.inc`, `rd_scenery_vk.inc`, `rd_relief_vk.inc`, `rd_dof_vk.inc`, and `rd_water_vk.inc`; no other T1-T14 function has a namespace mismatch.

STATUS: DONE
