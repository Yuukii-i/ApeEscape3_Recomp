Task CLEAN1

Nothing was built or run. Edits were made by scripted hunk reverts to HEAD plus hand edits. Line endings kept (CRLF; rd_dof_vk.inc and the shaders are LF).

## Lines added / removed (git diff --numstat --ignore-cr-at-eol), before -> after
- gs/gs_frontend.cpp: +2088 -> +289 (-40)
- render/rd_view.cpp: +4081 -> +907 (-24)
- render/rd_gfx_vk.cpp: +670 -> +39 (-5)
- render/rd_texture.cpp: +317 -> +24 (FIX-T217 uniform-black test only)
- vu/vu1_func.inc: +315 -> +15; vu/ps2_vu1_core.cpp: +241 -> +2 (FIX-T180 only)
- gs/ps2_gif_arbiter.cpp (+196), ps2_vif1_interpreter.cpp (+218), ps2_memory.cpp (+54), platform/ps2_sdl_platform.cpp (+78): fully back to HEAD
- render/rd_dof_vk.inc: +247 (kept; tags tidied); shaders: dof_coc +49, dof_comp +104 (kept); dof_gather back to HEAD; dof_smooth 1 line; rd.frag back to HEAD
- Untouched: EeScheduler.cpp (+1, FIX-T201d ps2xEeRdram), rd_gfx.h (DepthFunc::Less), rd_gfx_gl.cpp, CMakeLists.txt (cs_blur/cs_soft rules). No .h file edited.
- Total added in src+shaders: about 8466 -> about 1400.

## Removed
All probe/CSV/PNG/log/key code of T145-T221: CSLOG, oracle/compare, T165 skip buffer, T167, T168-T174, T182/T185/T188/T192 masks, DOFLOG counters, CUTIN/BARS/band/scis/cutsig logs, FATES, BATCHLOG, DUMP2D, FILMLOG, T213/T214 tallies, VK_FRAMES, RD_ZQ, shared texture decode refactor (T156/T158), compare readback (T160), unused blitTextureRegion/createRenderableTexture (native copy chain), unused hybrid uniforms in dof_gather/dof_smooth.
T215 (tail skip) and T218 (FILMFIX) removed to HEAD behaviour. T210 tail fade, T216, T217/b, T220 do not use them (T210 lost only its `!s_big2dLog` probe clause).
T154 strict merge reverted to HEAD; FIX-T180 does not rely on it.
PS2X_RD_SPLIT is a HEAD switch (FIX-T91) and stays.

## Kept PROBE-tagged / retagged behaviour
- Skipping of the game's own DoF draws incl. destination-alpha masks: FIX-T146 (rdIsDofSkipBatch, rdDofSkipOn).
- rdClassifyDofBatch: FIX-T192. Hybrid focus blur T191/T193/T194/T196/T196b/T198/T223 with rdDofNativeOn; rdDofNative2dOn() is now just rdDofNativeOn() (FIX-T181).
- DOF_DEBUG (PS2X_DOF_DEBUG) and DOF_ZLOG (PS2X_DOF_ZLOG, PS2X_DOF_ZSCALE) kept and retagged.
- Letterbox bars T199/T199e/T200*/T201* (guest bytes via ps2xEeRdram), PS2X_RD_BARS, PS2X_BARS_ROWS; T203 idle fix; T210; T216; T217/b; T220; T221; T222/T222b/T224 (cs_blur, cs_soft, rd_csblur_vk.inc).

## Possible default-behaviour changes
- rd.frag no longer writes gl_FragDepth (the T148 probe); same value on the default path, early-Z behaviour may differ.
- dropDof in gs_frontend simplified to `rdDofSkipOn() && isDofBatch && !rdDofNativeOn()` (equal to the old default with mask 7). alphaOnlyFix0 lost its t185 clause (default mask 0 = always true).
- T215/T218 reverted: the frozen cut-in tail-clear and film-fix behaviour go back to HEAD.
- Stale prototype of rdgfx_vk::dofDrawHybrid in rd_gfx_vk.cpp (bool hasComp44) was changed to match the definition (comp44Count, comp44Alpha). It was an unused overload before.

## Undecided / for review
- FIX-T199 isBarCand black-bar sprite admission in gs_frontend (H-BARS-SPRITE refuted but it forces behaviour): kept.
- t200dNoteLetterboxCopy is called in both vertexKick and queueDraw; FIX-T199b record3dBarScissor/barsHaveBand may be superseded by the T201 guest-byte bars. Kept.
- shaders/water_bay.frag is untracked and unused; left in place.
- log2dReason (HEAD RD62 probe) and the PROBE-E5a calls stay as in HEAD.
- Not compiled: expect possible unused-variable warnings (e.g. `ok` in hybrid DoF run) or a missing symbol if a removed helper was still referenced; a final grep of removed names found none.
- Checks done: braces and #if balance equal to HEAD in all touched files; every kept PS2X_* switch is still read.

## Follow-up
- Compile error fixed: rd_view.cpp texId restored to `const unsigned int texId = ps2xRdGetTextureForBatch(...)` (a local decl had been turned into an assignment by an earlier hunk revert). Rechecked the other `texId` decls: all fine.
- Removed dead code (grep-confirmed): s_dofVTexId and both branches; g_ps2xLetterboxSeq/Rows, t200dNoteLetterboxCopy and its 2 calls, lbSeq; bars counters (barsDrawnThisFrame, LastY0/Y1, KeptByFilter, SeenInRdLoop, DrawnCount) and the fromSignal parameter; DOF_ZLOG 3D part (Dof3dBest, noteDof3dBest, [dof3d] block, s_dofZLogOn; [dofz]/[dofperf] kept); unused `ok` in runHybridDofIfFirst.
- Cosmetic: t189DofKind -> dofKindRaw; log2dReason indentation restored; FIX-T217 tag only on the first line of ps2xRdIsUniformBlackTex. The `} // T144` block indentation left as is.
- Braces and #if balanced; line endings CRLF kept. rd_view now +793, gs_frontend +248.

STATUS: DONE
