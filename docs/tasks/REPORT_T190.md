Task T190

Implemented `PROBE-T190` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (only `.cpp` modified, no headers):
- Extended `CsDraws2dLogRow` with `alpha`, `test`, `zbuf`, `frame`, `tex0`, `afterSerial`, `texSerial`, `dofKind`, `rdIsDof`, `blendState`, `mask`, `use2dZ`, and `afail`.
- Appended `alpha_hex,test_hex,zbuf_hex,frame_hex,tex0_hex,after_serial,tex_serial,dof_kind,rd_isdof,blend_state,mask,use2dZ,afail` to the `logs/cs_draws2d.csv` header and row `std::fprintf`.
- Parameterized `recordCsDraw2d(drawBlendState, drawMask, drawUse2dZ, drawAfail)` inside `emit2dBatch` and captured `g_rdMaskCur` at the draw call site (before `t185SavedMask` / `sMask` / `savedMaskFix0` restoration) so `blend_state` and `mask` reflect the actual draw-time values, with `0x%llx` formatting for the 64-bit hex columns.

STATUS: DONE
