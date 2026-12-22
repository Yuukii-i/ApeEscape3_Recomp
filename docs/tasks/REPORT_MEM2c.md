Task MEM2c

Moved `rdForgetTexParams(unsigned int texId)` out of the anonymous namespace in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
- Removed lines 1569-1572 (`void rdForgetTexParams(unsigned int texId) // FIX-MEM2b` through `} // FIX-MEM2b`) from inside the anonymous namespace.
- Inserted the same 4-line definition immediately after `} // namespace` (before `static std::atomic<int8_t> s_rdViewOnCache{-1}; // PERF-PF1`), giving it external linkage while keeping `g_rdc` visible in the same translation unit.
- No other files or lines were modified.

STATUS: DONE
