# Task STUDIO3 - sceGsExecStoreImage without waiting for the GS worker

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/GS.cpp and PS2Recomp/ps2xRuntime/src/lib/gs/ps2_gif_arbiter.cpp.
NO header changes (use extern "C" declarations in GS.cpp, like the other ps2_gs_async_* functions). Mark new
lines // FIX-STUDIO3.

## Ground truth (measured, log play_1222_0027, STUDIO2b build)
- The TV studio calls sceGsExecStoreImage (GS.cpp:677) ~58 times per second (256x256 PSMCT32 readbacks; the
  game uses them as TV-screen pictures). The Vulkan side no longer waits (STUDIO2b: syncs=0).
- The EE thread still spends ~10% of its samples in std::mutex lock inside sceGsExecStoreImage: GS::
  consumeLocalToHostBytes (gs_frontend.cpp:6283) locks m_stateMutex, which the GS worker thread (PS2X_GS_ASYNC=1,
  ps2_gif_arbiter.cpp gsAsyncWorker ~299) holds while it works through the queued draws. So every capture waits
  until the worker has drawn everything queued before it. The local->host transfer itself runs on the worker.

## What to build
1. ps2_gif_arbiter.cpp: `extern "C" bool ps2_gs_async_post(void (*fn)(void *), void *user)`.
   Returns false when async GS is off or not started (caller then uses the old path). Otherwise: gsFlushPending();
   under st.m take ticket = st.enqueuedPkts; if ticket <= st.processedPkts and the worker is idle (q empty, not
   busy), unlock and run fn(user) on the caller thread; else append {ticket, fn, user} to a new
   std::deque in GsAsyncState. The worker must run each callback right after it has finished packet number
   `ticket` (counting like processedPkts) and before it processes the next packet, in BOTH loops (single-pop
   ~320 and batch ~361: inside the batch, run it after batch[i] when start+i+1 == ticket, where start =
   processedPkts when the batch was popped). Run callbacks without holding st.m. ps2_gs_async_fence and
   wait_ticket must also wait for callbacks whose ticket is already reached (they must not return while one of
   them is pending or running).
2. GS.cpp sceGsExecStoreImage: async mode when env PS2X_STOREIMG_ASYNC is not "0" and async GS is on.
   Per request key (img.vram_addr, x, y, width, height, psm, vram_width, dstAddr) keep a static entry:
   std::vector<uint8_t> bytes; std::atomic<int> state (0 empty, 1 in flight, 2 ready); uint32_t pktAddr
   (packet allocated once per key with guestMalloc and never freed; a hard cap of 16 keys, beyond it old path).
   a. state 0 (first call): old synchronous path (as today), and also copy the result into bytes; state = 2.
   b. state 2: memcpy bytes -> dst (the previous capture). Then build the packet in the entry's pktAddr, kick the
      GIF DMA exactly as today (lines 746-752), then ps2_gs_async_post(callback, entry). state = 1 before the post.
      The callback (runs on the GS worker) calls runtime->gs().consumeLocalToHostBytes(bytes.data(), size)
      and then sets state = 2 (release). If post returns false, consume synchronously into bytes and set 2.
   c. state 1 (previous request not finished yet): memcpy bytes -> dst only if a ready copy was ever made
      (keep a bool haveData), do not kick a new request.
   Return 0 in all these cases. Copying bytes -> dst while state==1 must not race the callback: use a second
   buffer (double buffer: callback fills back, swaps to front under a small std::mutex owned by the entry).
   Before relying on it, check that processPendingTransfers has copied the 80-byte packet into the GIF queue
   (so reusing pktAddr next frame is safe because state 1 blocks reuse until the callback ran). Report what you found.
3. Keep syncCoreSubsystems and the ps2TraceGuestRangeWrite call. PS2X_STOREIMG_ASYNC=0 = exact old behaviour.
4. Optional log when PS2X_L2H_LOG=1, once per second: `[simg] calls= served= kicked= sync= busy=`.

## Acceptance (Claude measures)
- Studio spot: no `sceGsExecStoreImage` mutex frames in the [eeprof] wait list (was ~516 per 5 s), [syncv] d1
  close to 60, TV screens and radar preview still update.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STUDIO3`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STUDIO3 FINISHED ===` (or `=== TASK STUDIO3 BLOCKED ===`)
on its own line.
