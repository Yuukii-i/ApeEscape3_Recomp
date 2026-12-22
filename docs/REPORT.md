Task BLK2

## Summary
Implemented `FIX-BLK2` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` to prevent 2D-only split segments (such as full-screen post-process passes) from being published as standalone frames when a multi-boundary flip (`s_rdSplitOn && nQualBounds >= 2u`) splits into multiple published frames.

## Changes Made
1. **Main-3D segment detection & merging (`FIX-BLK2`, `gs_frontend.cpp`)**:
   - After `s_rdKickRecs` is re-partitioned across the `pubFrameCount` split segments, if `s_rdSplit2dMergeOn` is enabled and `pubFrameCount > 1u`, each segment is checked via `segHasMain3D` using the same criterion used when building `s_pubRanges` for `ps2xRdPublish2D`: at least one `RdKickRec` in `pf.kickRecs` matching `(!ps2xRdHasDisplayFbp() || ps2xRdIsDisplayFbp(rec.fbp)) && rdScissorQualifies(rec.scW, rec.scH)`.
   - If at least one segment has main 3D draws (`firstMain < pubFrameCount`):
     - Leading segments without main 3D (`[0 .. firstMain - 1]`) are prepended in chronological order to `s_pubFrames[firstMain]`.
     - Subsequent segments without main 3D are appended to the previous published segment of the same flip (`s_pubFrames[writeIdx - 1u]`).
     - `mergeSegs` merges `verts`, `batches` (adjusting `b.first` vertex offsets), `fba`, `cutSeqRecs`, `kickRecs`, `rtSk`, `plSk`, and `gMin`/`gMax`.
     - `pubFrameCount` is compacted to `writeIdx`, `s_rdCutBlkMerged` is incremented by `mergedCount`, and `s_rdCutPub` / `s_rdCutSplitPubs` are decremented by `mergedCount` so merged-away segments are not counted as separate published frames.
   - If no segment in the flip has main 3D (`firstMain == pubFrameCount`), today's behaviour is preserved unchanged.
2. **One-boundary path check**:
   - Inspected the `nQualBounds == 1u` (`boundary-cut`) path in `gs_frontend.cpp`. It emits only a single frame via `pushSinglePubFrame` and keeps the tail for the next flip, so it does not split one flip into multiple published frames and is not the same mechanism. Left untouched.
3. **Counter & `[cut]` log**:
   - Added `s_rdCutBlkMerged` (reset per `[cut]` window under `s_rd2dCapMutex`) and appended `blkMerged=%.1f/s` to the `[cut]` log line.
4. **Runtime switch**:
   - Added `s_rdSplit2dMergeOn` controlled by `PS2X_RD_SPLIT2D_MERGE` (default on; `PS2X_RD_SPLIT2D_MERGE=0` restores previous behaviour).

## Verification
- Not built or run (per task constraints: file read/edit tools only, no terminal/shell commands).

STATUS: DONE