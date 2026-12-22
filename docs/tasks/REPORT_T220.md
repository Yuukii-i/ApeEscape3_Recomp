Task T220

## Changes (rd_view.cpp only, no header edits, not built)
- FIX-T220: the FIX-RD65 "tall" menu-panel test (~line 6662) now skips batches with ABE on, ALPHA B (bits 2-3) == 2 (zero) and D (bits 6-7) == 1 (Cd), which is the additive flare Cs*Ad + Cd. Env PS2X_RD_MENU_NOADD, default ON, "0" restores the old behaviour. The dim test is unchanged.
- PROBE-T220: every `[t219]` line now ends with `test=%llx frame=%llx fba=%d`. b.test and b.frame are Rd2DBatch fields. FBA is not stored in the batch, so it is written as fba=-1.

## Alpha channel in the render target (from code, not observed at runtime)
- 2D batches such as the bars (ALPHA 0x42, As 0x7b): applyRdBlend (~3384) sets the colour blend to Cd - Cs*As, using the ReverseSubtract equation. The alpha blend is fixed at src factor One, dst factor Zero, Add. So the target alpha becomes the fragment's source alpha, which is the vertex alpha As (0x7b, about 0.96 after /128), the same as the GS writing As.
- 3D geometry: the path is the same (computeRdBlend, then applyRdBlend at ~10718). Alpha written is the vertex/fragment source alpha, unless the colour mask (FBMSK, applyRdFbmsk) removes the alpha bit.
- Exceptions: FIX-SUN3 alphaOnlyFix0 (~8963) draws with a colour mask of alpha only. It writes fixAlpha, or As for the 0x64 DoF case, for the 0x68/0x64 ALPHA batches.
- Not checked: whether the fragment shader rescales alpha. fixAlpha is passed as a uniform.

## DATE (FEAT-RD25)
- applyRdDate (~3093) is called for 2D batches (~8957) as well as 3D batches (~10710). It only acts when TEST.DATE (bit 14) is set. If the batch has ABE it keeps the batch's own blend (FEAT-RD31). Without ABE it substitutes sk=6 or 7 (DATM0 or DATM1), which blends by the destination alpha. In both branches it then masks off the alpha write.
- So yes, it applies to 2D batches. Whether it fires for the bars or the film tiles depends on their TEST register. The new `test=` field in the dump will show that. DATE behaviour is not changed.

STATUS: DONE
