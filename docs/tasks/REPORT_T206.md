Task T206

Implemented `// PROBE-T206` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:

- Added file-scope `std::atomic<uint32_t>` variables `s_t206Cc0`, `s_t206Cc1`, `s_t206Tfx`, `s_t206Tcc`, `s_t206Abe`, `s_t206Alpha`, and `s_t206Fix`.
- In `GS::queueDraw`, inside the `PROBE-T204` branch where `s_t204DispFromFb0` is incremented (`batch.state.prim.tme && ctx.tex0.tbp0 == 0u`), stored (last copy wins):
  - `cc0` and `cc1` packed as `r | (g << 8) | (b << 16) | (a << 24)` from `m_vtxQueue[0]` and `m_vtxQueue[batch.vertexCount - 1u]` when `batch.vertexCount > 0u`.
  - `tfx` (bits 35-36) and `tcc` (bit 34) from `rdPackTex0(ctx.tex0)`.
  - `abe` from `batch.state.prim.abe`.
  - `alpha` (low 8 bits) and `fix` (bits 32-39) from `ctx.alpha`.
- In `GS::latchHostPresentationFrame()`, inside the `PROBE-T202` (`PS2X_LATCH_LOG=1`) block:
  - Added `cc0`, `tfx`, and `abe` to `LatchLogKey` (and `operator==`) and populated them in `key`.
  - Appended `cc0=%08x cc1=%08x tfx=%u tcc=%u abe=%u alpha=%02x fix=%02x` to the `[latch]` `ps2xSafeLog` line.
- No headers or CMake files modified; no build, game run, or commit performed.

STATUS: DONE
