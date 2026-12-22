Task T221

Not built, not run (per spec).

## Lines touched (all under PS2Recomp/ps2xRuntime/src/lib/render/)
- rd_gfx.h ~26-31: `DepthFunc` gets `Less` appended last (Lequal=0, Always=1, Less=2).
- rd_gfx_vk.cpp ~336-338 (PipelineKey::pack), ~2136 (depthCompareOp: Always->ALWAYS, Less->LESS, else LESS_OR_EQUAL).
- rd_gfx_gl.cpp ~418: Less -> 0x0201 (GL_LESS).
- rd_view.cpp: ~13-19 (`g_rdAlwaysFunc` bool -> int, new `rdT221GreaterOn()` reading PS2X_RD_2DGREATER once, "0" = old behaviour, `#include <cstdlib>` added before it); emit2dBatch ~8951 (wantFunc2d); restores at ~9588 and ~11779 (now `= 0`; the `if (g_rdAlwaysFunc)` test already fires for nonzero); [t219] dump line ~6967-6980 (PROBE-T221).

## Pipeline key layout (uint64, PipelineKey::pack)
blend 0 | srcRgb 1-3 | dstRgb 4-6 | srcAlpha 7-9 | dstAlpha 10-12 | eqRgb 13-14 | eqAlpha 15-16 | colorMask 17-20 | depthTest 21 | depthMask 22 | **depthFunc 23-24 (2 bits, was 1)** | **cull 25 (was 24)** | **samples 26-32 (was 25-31)**. Fields only moved up; no overlap, fits in 64 bits.
Checked: pack() is the only producer; its consumers are the in-memory `s_vk.pipelines` map and `lastPipePacked` (opaque compares). No unpacking/shifting of the packed key elsewhere, and no on-disk pipeline cache exists (grep: no vkCreatePipelineCache). Other depthFunc uses (vk 3537 equality, 4586/4707/4789 `== Always` checks, .inc files copy the field into stKey / test `== Always`) treat Less like Lequal. The SamplerKey pack is unrelated.

## State tracking
`g_rdAlwaysFunc`: 0 = Lequal, 1 = Always, 2 = Less. emit2dBatch computes wantFunc2d = zAlways2d ? 1 : (use2dZ && ztst==3 && env on ? 2 : 0) and calls setDepthFunc only on change. Both existing end-of-2D restores reset to Lequal whenever the state is nonzero, so Less cannot leak into 3D or the next frame (same paths that already handled Always). 3D draws untouched.

## Batch merging
The 2D merge loop (rd_view.cpp ~9547) already separates batches on `test`, `frame`, `zbuf`, `scissor`; so one batch has one ZTST and a single depth func is valid. (The ~4109 merge also compares `test`.)

## Other ZTST=3 2D content
Not measured. Any 2D batch with ZTE=1 and ZTST=3 now uses strict Less; those would previously pass at equal depth. Run with PS2X_RD_2DGREATER=0 to compare. The T219 dump with PS2X_RD_DUMP2D=1 shows which batches use test=0x7000d.

## Uncertainties
- Equal-Z is still inferred; the new `zbuf=`/`z0=` fields on [t219] lines verify it.
- Bar depth: rd has TWO bar sources. (a) Game bars (TEST 0x3000d, ZTST=1 ALWAYS) are batches with zWrite2d && !use2dZ -> Always + depth write, mode2d=2, same vertex path as the tiles (z in local2dScratch pos[2]), so equal GS Z should give equal depth. Only differences: bars use ZBUF write enable and the Always func, while tiles use mode2d=2 with depth write per ZMSK; if ZMSK=1 on the tiles it still tests. (b) rd also draws its own synthetic letterbox bars (s_rdBars2dVao, ~8780-8815, drawLetterboxBars*) with depth test OFF and mode2d=1, so they write no depth. Where those are what covers the tiles, Less cannot hide the tiles, and the game bars (if present) have to supply the depth. If game bars are suppressed/filtered (FIX-T199 bar filter) the depth buffer holds nothing from them either. I did not verify which path is active in the cutscene.
- If bars write to depth with a different z than the tiles (z bias, vpScaleZ), the result differs from the GS; z0 in the dump will show.

STATUS: DONE
