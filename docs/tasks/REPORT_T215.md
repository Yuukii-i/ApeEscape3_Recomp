Task T215

File: PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp (only file touched; no header edits; not built).

Line ranges (approx, post-edit):
- ~4798-4800: file-scope s_t215FramesLogged, s_t215SmallFrame, s_t215TailSkip (env PS2X_RD_TAILSKIP, default ON, "0" = old behaviour).
- ~7820-7840 and the [t214] log call: T214 dump condition widened; new [t215] dump (uiTag 21 present AND local2dBatches < 60, max 4 frames); prefix passed via %s. A small frame takes the [t215] prefix instead of counting toward the 8 [t214] frames.
- ~8281-8285: std::vector<uint8_t> t215TailSkip sized to local2dBatches; allow2dIdx() returns false for marked indices.
- ~9118: skip-allow2dIdx log reason becomes "t215-tailclear-skip" for marked batches.
- ~11306-11330 (FEAT-RD36 block): per-batch skip path, t215SkippedCount/t215Truncated, [t215t] print.

How the tail loop consults the marks: draw2dUntil() already calls allow2dIdx(i2d) per batch (skips + logs + ++i2d) and allow2dIdx(j) in the merge loop (break). Marked batches fail allow2dIdx, so they are never drawn and never merged into a neighbour (merge loop breaks at them, and the batch before them ends its run). Marks are set after the 3D pass and before the tail draw (draw2dUntil(0,true)), so the 3D-interleaved calls are unaffected.

Logic: when a batch qualifies for the RD36 drop (past all existing continue/spare checks), scan later batches m in (k, n2d) for content = count>0, textured (prim bit 4), not ps2xRdIsFbFeedback(texSerial). Full-screen clears are untextured, so they never count as content. If content exists: mark k, continue scanning (later qualifying clears are marked the same way). Otherwise old truncation (n2d = k; ++s_tailClearsDropped; break) runs unchanged.

Uncertain:
- A later qualifying clear with no textured content after it still truncates the tail from that point (earlier marks stay); that matches "no content => old truncation".
- Fate name "t215-tailclear-skip" goes through log2dReason (logged only when the existing reason-dump/T214 fate flags are on); no separate counter.
- Marked batches are also excluded from any other allow2dIdx user (only the tail draw uses them after marking).
- [t215t] prints only when PS2X_RD_BATCHLOG=1 and the frame was a [t215] frame.

STATUS: DONE
