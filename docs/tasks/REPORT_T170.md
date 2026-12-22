Task T170

## Decision Sites
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:7881-7945` (`isCopyBoundary` boundary candidate decision & logging)
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:7958-8088` (`isFullScreenClear` `acceptBoundary` / `acceptWhy` / `rejectWhy` decision & logging)
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp:3745,3773,3930,4019` (flip-time flush of buffered `logs/cs_bounds.csv` rows with `wasSplitPublished=1` on `boundary-cut-split` and `0` otherwise)

## `why` Values Added
Accepted:
- `copy_boundary_pausefix` (copy boundary accepted when `s_rdPauseFixOn` is enabled and `bIdx > 0 || s_rdBoundaries.empty()`)
- `first_opaque` (`!s_rdHasLastBoundary && isOpaque`)
- `ema_gap_ok` (`gap >= minGap`)
- `nocut_breaker` (`s_rdPauseFixOn && s_rdNoCutStreak >= 3u`)
- `adapt_avg3` (`s_rdCutAdapt && s_rdRejRingCnt == 3u` adaptive average)
- `opaque_no_ema` (`bSerial < s_rdLastBoundarySerial && isOpaque`)
- `armed_copy_override` (`!acceptBoundary && (s_rdCutCopy || s_rdPauseFixOn) && s_rdCopyArmed`)

Rejected / Non-boundary:
- `copy_bidx0_nonempty` (`isCopyBoundary` with `bIdx == 0 && !s_rdBoundaries.empty()`)
- `copy_armed_only` (`isCopyBoundary` when `!s_rdPauseFixOn`, only arms `s_rdCopyArmed`)
- `dup-copy` (`isCopyBoundary` when `bIdx == s_rdLastCopyBIdx`, matches `s_rdCutWhyReason`)
- `not-opaque` (`!isOpaque` when `!s_rdHasLastBoundary` or `bSerial < s_rdLastBoundarySerial`, matches `s_rdCutWhyReason`)
- `gap<minGap` (`gap < minGap` and not accepted by breaker/adapt/override, matches `s_rdCutWhyReason`)

## Columns Added
### `logs/cs_bounds.csv` (new file, capped at 5000 rows/s, gated on `PS2X_CSLOG=1`)
`candidate_idx,serial,prev_accepted_serial,gap,ema,minGap,accepted,why,isOpaque,isCopyBoundary,isFullScreenClear,isFadeQuad,copyArmed,cutCopyOn,pauseFixOn,prim_hex,tex0_hex,frame_fbp_hex,tbp_srcFbp_hex,wasSplitPublished,csv_frame_at_log`

### `logs/cs_frames.csv` (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:1052,1630-1670`)
- `bnd_cand` (per-frame delta of boundary candidates)
- `bnd_acc` (per-frame delta of accepted boundaries)
- `bnd_acc_close` (per-frame delta of accepted boundaries with `gap < 0.6 * ema`)
- `bnd_acc_why_top` (most frequent accepted `why` string this frame, or `none`)

STATUS: DONE
