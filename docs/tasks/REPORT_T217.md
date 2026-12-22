Task T217

Placement: rd_view.cpp FIX-UI5 layout pass (`if (s_uiLayout && uiTag != 0u)`, ~line 6925+). Tag 21 has anchor 0 (centre), so every vertex goes through mapX = c + (v-c)*scaleToShader, which squeezes the 4:3 content into the centre region. Full-screen batches (minX<=1 and maxX>=fbW-1 and tall) are skipped earlier (stretch naturally); the black closing tile is not tall, so it was mapped to the pillar edges.

Change (FIX-T217, env PS2X_RD_CUTIN_STRETCH, default on, "0" off): for uiTag 21 batches when scaleToShader < 0.999 and not a sun item:
- Black test: textured batches use new rd_texture.cpp function ps2xRdIsUniformBlackTex(serial): looks up the decoded content (g_contentMap via serial -> content id), checks every texel RGB == 0 (alpha ignored), result cached per content id in a static map (cleared at 4096 entries; not cached when content is missing). Feedback textures are excluded. Untextured batches: vertex 0 rgba RGB == 0.
- If black: left edge stretched when |minX| <= 1.5, right edge when |maxX - fbW| <= 1.5. Vertices whose original x equals minX go to screen x 0, those equal to maxX go to fbW (screen edges in shader coords). UVs untouched. Other vertices still use mapX. Scissor of such a batch is widened to 0..fbW-1 so it is not clipped. Streaks, face, text are not black so unaffected.
- Probe (under PS2X_RD_BATCHLOG=1, max 40 lines): `[t217] f= i= stretched=L|R|LR x0= x1= -> ..`.

Lines touched: rd_view.cpp: extern decl at line 35; block before the mapX vertex loop in the FIX-UI5 branch (marked FIX-T217/PROBE-T217). rd_texture.cpp: new function ps2xRdIsUniformBlackTex before ps2xRdGetTextureForBatch (local extern, no header edit). Not built or run.

Caveat: if the tile's "left edge" is slightly inside GS x=0 by more than 1.5 px, or the black texture is not fully RGB zero (e.g. dithered), nothing stretches; check the [t217] log.

STATUS: DONE

## T217b
Edge test changed (FIX-T217b, rd_view.cpp, same block before the mapX loop): stretch left if minX <= 1.5 and maxX > 0; stretch right if maxX >= fbW-1.5 and minX < fbW; only for black batches with width (maxX-minX) >= 300 (the ~103 wide join tile is never stretched). Uniform-black test and PS2X_RD_CUTIN_STRETCH gate unchanged.
Probe (PS2X_RD_BATCHLOG=1): new `[t217] cand f= i= isBlack= tex= x0= x1= w= L= R=` line for the first 40 tag-21 batches reaching this block (stretched or not, black or not); the old `[t217] ... stretched=` line still prints for stretched ones. If zero cand lines appear, tag-21 batches never reach this branch (earlier continue, scaleToShader >= 0.999, or isSunItem).
Not built or run.

STATUS: DONE
