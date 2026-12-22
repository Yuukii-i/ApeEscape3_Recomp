Task T218

Files: PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp only (no headers). Not built, not run.

## Lines touched (all marked PROBE-T218 / FIX-T218)
- ~line 31: file-scope scope-exit helper `T218Guard` (+ deduction guide).
- ~6886-6920: per-batch guard in the FIX-UI5 layout loop (after `uiTag` is computed). On every exit of the iteration (including each `continue`) it (1) FIX: if PS2X_RD_FILMFIX != "0" and the batch had a scissor, re-asserts the game's original Y scissor bits (y0 bits 32..42, y1 bits 48..58); (2) PROBE: with PS2X_RD_FILMLOG=1 logs `[t218] ...` (cap 300) for batches whose input bbox is height >= 250 and width <= 120.
- Path labels (`t218Path`, `t218Anchor`) set at: tag-fullscreen-stretch, tag-layout/center/left/right, untagged-fxstretch, untagged-widestretch, untagged-center, untagged-left, untagged-right.

## Answers (from code reading = INFERRED; probe data not yet collected)
(a) No rd 2D path touches the Y part of the batch scissor. Every scissor edit in the layout loop (FIX-T217, SUN5, T124, LSEL, UI6, snow, TV) masks only bits 0..10 (x0) and 16..26 (x1). Y bits are passed unchanged to applyScissor (~line 8240), which maps y0/y1 with the same fb->viewport scale as vertices. So if the strips run full height in our output, the batch scissor the game gave them is probably already full-height (SCISSOR not used for the bars-limiting) and the limit on real HW comes from somewhere else (strip geometry itself, draw order with the bars drawn over them, or a per-frame different batch). The FIX is therefore a defensive no-op unless some other code changes the Y bits; the `[t218]` log (scissor= vs scissorOut=, bboxIn vs bboxOut) will show which case it is. If scissor y0/y1 in the log is 0..447 then the game does not limit the strips by scissor and the next step is to compare draw order of strips vs bars (strips likely drawn before bars on HW, or bars drawn untextured with alpha that our compositing treats differently).
(b) No frame-count based detection exists in the layout. Placement depends per frame on: batch uiTag (tag!=0 -> FIX-UI5: anchor 1/2 only for q==11,10, or q==5 mixed HUD; every other tag is anchor 0 = CENTRE scaling = 4:3 edge); for tag 0: `menuFrame` (centres everything = 4:3 edge) else edge-anchored via cx (16:9 edge). The 4:3-then-16:9 jump is therefore most likely the strip batch changing uiTag (e.g. tag != 5 at first, then 5) or `menuFrame` being true for the first frames of the cutscene (menuLayer trigger in the earlier detection block ~6639-6722). Unclear without data; I did NOT change placement. The probe prints tag, anchor, path and menuFrame per frame, which will identify the exact cause.

STATUS: DONE
