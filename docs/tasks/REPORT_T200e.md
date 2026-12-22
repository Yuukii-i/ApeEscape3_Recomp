Task T200e

Updated `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (marked `// FIX-T200e`):
1. Extracted the T200d letterbox copy detection (with the `PS2X_RD_BARS=0` gate, sprite/tme/psm0/fbp checks, `xyoffset` bbox calculation, `g_ps2xLetterboxRows` store, and `g_ps2xLetterboxSeq` increment) into `static void t200dNoteLetterboxCopy(const GSContext &ctx, const GSPrimReg &prim, const GSVertex *v, uint32_t nv)`.
2. Replaced the inline T200d block in `GS::queueDraw` with a call to `t200dNoteLetterboxCopy(batch.state.context, batch.state.prim, &m_vtxQueue[0], static_cast<uint32_t>(batch.vertexCount))`.
3. Added a call to `t200dNoteLetterboxCopy(batch.state.context, batch.state.prim, &m_vtxQueue[0], static_cast<uint32_t>(batch.vertexCount))` in `GS::vertexKick` inside the deferred display-copy branch right before `s_deferredDisplayCopyBatch = batch;`.

No headers or CMake files were modified. No build, game run, or commit was performed.
STATUS: DONE
