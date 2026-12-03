# Task T17: one last link error (namespace mismatch)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T17.md, task id T17. Tiny task.
Link error: unresolved `rdgfx_vk::(anonymous namespace)::waterCopyShoreGrid(float*, unsigned&, std::vector<float>&)`.
It is declared inside an anonymous namespace in rd_gfx_vk.cpp (line ~880), but DEFINED in rd_water_vk.inc line ~2468 AFTER the
`} // namespace` that closes the anonymous namespace at line ~2466, so it lives in rdgfx_vk instead.
Fix: put the definition back inside an anonymous namespace (move it above the closing `} // namespace` at ~2466, or wrap it in
its own `namespace { ... }`). Keep the signature identical. Then check that no other function declared in the anonymous
declaration blocks of rd_gfx_vk.cpp (~lines 872-885 and ~4447-4458) is defined outside an anonymous namespace in the .inc files.
