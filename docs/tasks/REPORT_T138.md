Task T138

Implemented TV power-off scratch-copy UV mapping (A) and simplified Rule b skipping (B) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:

A. TV scratch-copy UV mapping:
- Updated `rdIsTvCopyToScratchBatch(const Rd2DBatch &b)` to match any non-empty textured 2D batch targeting scratch page `0x70` (`(b.frame & 0x1FFull) == 0x70ull`) whose `tex0` references a display framebuffer page (and not `0x70`).
- Added TV-run mapping state (`s_tvMapValid`, `s_tvMapDst[4]`, `s_tvMapSrc[4]`), reset alongside `s_tvRunActive` on GPU reset and when a TV run ends after 10 missed draws.
- In `if (hasNew2d)`, when `rdTvFxOn()` is enabled and a TV band batch is present (`rdFindNonFullE00Batch`), scanned `g_rdGpu.local2dBatches` for copy-into-scratch batches, accumulated their `dst` rect (vertex `pos` in scratch pixel space) and `src` rect (vertex `uv * (cTexW, cTexH)` in display pixel space), and updated `s_tvMapDst`/`s_tvMapSrc` when valid.
- When a TV composition has no valid copy batch, reused `s_tvMapDst`/`s_tvMapSrc` if `s_tvMapValid` is true, or fell back to identity `(0, 0)-(fbW, fbH)`.
- Logged `[tvmap]` once per TV composition (capped at 40 lines, gated by `rdTvLogOn()`) with `seq`, `copies`, `dst`, and `src`.
- Replaced the T128 UV scaling loop on TV band batches with the affine mapping `p = uv * (texW, texH)`, `src_px = src.min + (p - dst.min) * src.size / dst.size`, `uv = src_px / (fbW, fbH)`. Non-TV batches are untouched.

B. Rule b:
- In the `orderOn` queue check, during an active TV run (`s_tvRunActive`), any non-TV composition with 3D content (`nHas3d`) now sets `tvSkipRule = 'b'` directly without requiring a copy-into-scratch batch. Rule a, the 2-call `tvWait`, and `[tvskip]` logging are preserved.

Not built or run per task instructions.

STATUS: DONE
