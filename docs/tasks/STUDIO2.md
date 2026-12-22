# Task STUDIO2 - TV studio screen captures: own readback buffer, no GPU wait

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/gs/ps2_vk_gs_backend.cpp (no header). Mark new lines // FIX-STUDIO2.

## Ground truth (measured)
- In the TV studio the game reads back a 256x256 area of GS memory about 50 times per second (local->host
  transfer, BeginTransfer dir==1, line ~1126). Each call ends in syncPages(pg,1) -> flush(&down) which submits all
  recorded draws and waits for the GPU fence: ~3.5 ms each, 160-200 ms per second lost. [l2h] counters confirmed.
- FIX-STUDIO1 (syncPagesBoundedStale, ~3289) never avoids that wait: it needs asyncOk_ (only with
  PS2X_PRESENT_ASYNC=1) and !asyncPending_ (the present slot is always in flight when that is on). Logs show
  aOk0=all, or aPend=all with PRESENT_ASYNC=1.
- Every flush() waits on its fence. A fence wait covers all earlier submissions on the same queue.

## What to build (one-frame-old capture, own buffer, never touching alt_/snap_)
1. New member `Buf cap_;` created next to down_ (line ~1751, same size kVramSize, same flags as down_).
   If creation fails, set bool capOk_ = false and use the old path (syncPages).
2. Counter `uint64_t waitedSubmits_ = 0`: in flush(), after a successful vkWaitForFences and ++submits_, set
   waitedSubmits_ = submits_. Do the same at every other place that waits successfully on a fence for a
   submission that went through ++submits_ (present fence wait ~1265, completeRtAsync ~3172), using the submits_
   value that submission had. If unsure for a site, leave it: a missing update only makes captures older.
3. Per capture key (same key as FIX-STUDIO1) keep: PageSet pages, uint64_t seq, bool pending, bool haveData,
   uint32_t firstPendingPresent, in a std::unordered_map<uint32_t, CapState> capState_.
4. New `bool syncPagesCapture(const PageSet &need, uint32_t key)` replacing the syncPagesBoundedStale call at
   ~1140 (keep syncPagesBoundedStale in the file, unused). Logic:
   a. dirty = (gpuColor_ | gpuZ_) & need. If empty: return true.
   b. If st.pending and waitedSubmits_ >= st.seq: for each page in st.pages that is STILL set in gpuColor_|gpuZ_,
      memcpy that 8192-byte page from cap_.map to host_ (pages no longer GPU-dirty were synced later, so host_ is
      newer: skip them). Do not change gpuColor_/gpuZ_ or call publishGpuDirtyMask. st.pending=false;
      st.haveData=true.
   c. If !st.pending: record a copy of the `dirty` pages vram_ -> cap_ into the CURRENT command buffer without
      submitting: beginRecording(); endPass(); the same bufBarrier + vkCmdCopyBuffer + host-read barrier as
      flush() lines ~2289-2298 but with cap_.b. st.pages=dirty; st.seq=submits_+1; st.pending=true;
      st.firstPendingPresent=presents_.
   d. If !st.haveData (first capture of this key): syncPages(dirty,1); return true (old behaviour, once).
   e. Bound: if st.pending and presents_ - st.firstPendingPresent > 3: syncPages(dirty,1) (forced); return true.
   f. Otherwise return false (serve host_ as is: data from the last finished capture).
   Check that whatever runs between the recording in (c) and the next submit (resetRings, swapSlot,
   beginRecording on another slot, error paths) cannot drop the recorded copy. If a path can discard cb_
   without submitting it, clear every st.pending there, and say so in the report.
5. Keep PS2X_L2H_ASYNC=0 as the switch back to plain syncPages.
6. Replace the [l2h] printf with fields: calls stale recorded done first forced syncs btMs. Remove the
   STUDIO1b-only counters (aOk0, aPend, cmpRef, rtOff, notRec, startFail, doneNow, pendDone, sameThr, otherThr,
   lkMs, cnMs) and their code in ConsumeLocalToHostBytes. Keep the once-per-second rate and the PS2X_L2H_LOG gate.

## Acceptance (Claude measures)
- Studio spot: [l2h] syncs <= 5 per second, btMs < 20, [syncv] d1 near 60 while running back and forth.
- TV screens and the radar preview still update (at most a few frames late). Other levels unchanged.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STUDIO2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STUDIO2 FINISHED ===` (or `=== TASK STUDIO2 BLOCKED ===`)
on its own line.
