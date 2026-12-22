Task T181b

## Summary of Changes
- Removed the 5 duplicate `FIX-T181` helper blocks (`enum RdDofKind`, `rdClassifyDofBatch`, and `s_dof*` static variables) from `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (previously at lines 2036, 2540, 2597, 4424, and 5119; -219 lines total).
- Compared all 6 copies before deleting; all 6 were identical. Kept the single copy at lines 486-528 (after confirming `ps2xRdIsDisplayFbp` is declared at line 336).
- Verified other `FIX-T181` definitions and declarations across:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: `namespace rdgfx` forward declarations (lines 50-55), `rdDofNativeOn` (lines 1980-1989), and `execDofCopy` lambda (lines 7336-7413 before removal; all defined before first use).
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`: `rdgfx_vk::createRenderableTexture` (line 6028), `rdgfx_vk::blitTextureRegion` (line 6037), and `namespace rdgfx` wrappers (lines 6546-6557, `#else` stubs at lines 6571-6575).
  - `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`: `rdDofNativeOn` (lines 634-641).
- No build, game run, or commit was executed per task instructions.

STATUS: DONE
