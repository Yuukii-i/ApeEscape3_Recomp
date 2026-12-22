# Task STUDIO6 - TV capture request ordered through the VIF1 worker (no EE fence)

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp and PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/GS.cpp.
NO header changes (extern "C" functions declared in GS.cpp). Mark new lines // FIX-STUDIO6.

## Ground truth (log play_1222_1504, STUDIO5 build)
- MARK fence gone ([mk] nofence=60 fenced=0). The EE now waits ~15% of its samples in
  `ps2_vif1_fence < PS2Memory::submitGifPacket < PS2Memory::processPendingTransfers` (~860 per 5 s), owner guest
  0x284268, which calls sceGsExecStoreImage (0x404688) every frame. That is the async capture kick added by
  FIX-STUDIO3 (GS.cpp buildAndKick: GIF DMA register writes + processPendingTransfers). submitGifPacket
  (ps2_memory.cpp ~4456) fences the VIF1 worker first (~4393 comment: EE-thread submits must not overtake the
  VIF1 worker's PATH1/PATH2 packets). The fence is needed for ORDER (the TV picture is drawn through VIF1/PATH1
  before the capture), not because the EE needs the result now (STUDIO3 serves the previous capture).

## What to build
1. ps2_memory.cpp: `extern "C" bool ps2_vif1_post_host(void (*fn)(void *), void *user)`. When the VIF1 async
   worker is running: append a job that carries no VIF data but a host callback, in the SAME order as data jobs
   (respect the PERF-GF copier queue: the callback must run only after every job enqueued before it, copier
   jobs included, has been processed by the worker). The worker runs fn(user) on its own thread when it reaches
   that job. Return false when VIF1 async is off/not started (caller falls back). Add the callback fields to
   Vif1Job (fn, user) and handle the job in every place that pops jobs (worker loop, copier, any drain or reset
   path: on reset/flush run or drop the callback consistently and say which in the report). ps2_vif1_fence must
   still wait for such jobs like any other job.
2. GS.cpp sceGsExecStoreImage async path (FIX-STUDIO3, state 2 kick): instead of buildAndKick on the EE, write
   the 80-byte packet into the entry's pktAddr as now, then ps2_vif1_post_host(kickCallback, entry). The
   kickCallback (VIF1 worker thread) submits the packet as a PATH3 GIF packet the same way the worker submits
   its own GIF packets (the worker already skips the fence), drains/flushes it to the GS queue like
   processPendingTransfers would, and then calls ps2_gs_async_post(storeImgCallback, entry) exactly as now. Do
   NOT touch guest DMA registers (GIF CHCR/MADR/QWC) from the worker; build the submit from the packet bytes.
   If ps2_vif1_post_host returns false, keep today's EE path.
3. state stays 1 until storeImgCallback has run, so pktAddr is not rewritten while queued.
4. Switch PS2X_STOREIMG_VIFPOST=0 keeps today's behaviour. Extend the [simg] line with `posted=`.

## Acceptance (Claude + user)
- No `ps2_vif1_fence<submitGifPacket<processPendingTransfers` in the [eeprof] wait list in the studio.
- TV screens and the radar preview still update and never show pieces of each other. No hangs.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STUDIO6`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STUDIO6 FINISHED ===` (or `=== TASK STUDIO6 BLOCKED ===`)
on its own line.
