# Task STUDIO2b - submit the TV capture copy without waiting (screens update every frame)

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/gs/ps2_vk_gs_backend.cpp (no header). Mark new lines // FIX-STUDIO2b.

## Ground truth (measured, log play_1221_2302)
- FIX-STUDIO2 (syncPagesCapture) works: [l2h] calls=55 stale=55 syncs=0 btMs 2-8 per second (was ~180).
- But recorded=done=6 per second: the copy recorded into cb_ only completes when this backend next submits,
  which happens ~6 times per second in the studio. The TV screens visibly update at a low rate.
- Without PS2X_PRESENT_ASYNC=1 the alt slot (alt_, createAltSlot ~1817) is never created (asyncOk_ false), so
  the non-blocking submit used by startRtAsync (~3209: vkQueueSubmit on fence_, resetRings(), swapSlot(),
  completion via alt_.fence in completeRtAsync) is unavailable.

## What to build
1. Create the alt slot also when the capture path is in use: at ~1794, if !asyncOk_ and capOk_ and
   PS2X_L2H_ASYNC != 0, call createAltSlot(hv) and store the result in a NEW bool altOk_ (do NOT set asyncOk_,
   so present/gpuPres/RT behaviour is unchanged). altOk_ = asyncOk_ || that result. cap_ must be created before
   this point (move its makeBuf up if needed).
2. New `bool submitCaptureAsync()`: if !altOk_ or asyncPending_ or rtAsyncPending_ or !recording_: return
   false. Otherwise do what startRtAsync does after its copy (end gtCb timestamp if active, vkEndCommandBuffer,
   recording_=false, vkQueueSubmit(fence_), on success: rtAsyncPending_=true with rtAsyncPages_ EMPTY,
   rtAsyncRedirtied*_ cleared, orderAfterAsync_=true, ++submits_, rtAsyncSubmitSeq_=submits_, resetRings(),
   swapSlot(); on failure the same error handling as startRtAsync incl. clearCapPending()). Do not copy to snap_.
   Check that completeRtAsync with empty rtAsyncPages_ is harmless (no memcpy, no dirty-mask change) and that it
   sets waitedSubmits_ from rtAsyncSubmitSeq_ (STUDIO2 added that); fix it if not.
3. In syncPagesCapture:
   a. At the top (after capOk_ check): if rtAsyncPending_, call completeRtAsync(false) (non-blocking) so a
      finished capture submit is noticed and waitedSubmits_ advances.
   b. Right after recording a new copy (step c of STUDIO2), call submitCaptureAsync(). If it returns false the
      copy stays in cb_ and completes with the next normal submit (current behaviour).
4. [l2h] line: add `asub=%u` (successful submitCaptureAsync calls in the last second).
5. Nothing else changes. PS2X_L2H_ASYNC=0 still disables the whole path.

## Acceptance (Claude measures)
- Studio spot: [l2h] recorded and done >= 25 per second, syncs <= 5, btMs < 20; asub close to recorded.
- TV screens update smoothly; [syncv] d1 not lower than in play_1221_2302.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STUDIO2b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STUDIO2b FINISHED ===` (or `=== TASK STUDIO2b BLOCKED ===`)
on its own line.
