Task T212

Added `PROBE-T212` logging in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` inside `GS::queueDraw(const GSPrimitiveBatch &batch)` right before `t200dNoteLetterboxCopy(...); // FIX-T200e`:
- Reads `PS2X_CUTIN_LOG` once into `s_t212LogOn` (only active when set to `"1"`).
- Arms `s_t212FramesLeft = 240u` (re-arming on every trigger, decrementing on `ps2xRdGetCsvFrame()` changes) when a batch has `prim.type == 6u` (SPRITE), `prim.tme`, `ctx.tex0.tbp0 == 0u`, `ctx.frame.fbp != 0u`, and `ctx.alpha == 0x28ull`, logging `[t212] trigger f=%u abs=%llu`.
- While armed and `batch.vertexCount > 0u`, logs `[t212] f=%u abs=%llu ser=%x geom=%d fbp=%x disp=%d main=%d scq=%d prim=%u tme=%d abe=%d nv=%u bbox=%d,%d-%d,%d tbp=%x psm=%x tw=%u th=%u alpha=%llx test=%llx rgba0=%08x fate=%s` with a total cap of 8000 lines (`s_t212Lines`), using `GetTickCount64()` under `#ifdef _WIN32` (0 otherwise), `s_rdCurSerial`, `isGeomKick`, `ps2xRdIsDisplayFbp`, `ps2xRdIsMainPass`, `rdScissorQualifies`, xyoffset-adjusted vertex bbox, `m_vtxQueue[0]` RGBA, and `bandFate`.
- No headers or CMake files were modified; no build, run, or commit was performed per task instructions.

STATUS: DONE
