# Task STUDIO1 - TV screen capture read-back without a GPU stall

Implement this now. Edit ONLY PS2Recomp/ps2xRuntime/src/lib/gs/ps2_vk_gs_backend.cpp. No headers.
Use ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit.
Mark every changed/added line `// FIX-STUDIO1`.

## Ground truth
- PCSX2: in the TV studio the game thread 0x284268 calls sceGsExecStoreImage (guest 0x404688) for the TV screens:
  local->host transfer of 256x256 PSMCT32 from VRAM 0 (BITBLTBUF 0x00040000, TRXREG 256x256).
- Our sampler (log play_1221_1755): from entering the studio, ~20% of all EE samples wait on the GS lock inside
  sceGsExecStoreImage; before the studio 0%.
- Code: GSVulkanBackend::BeginTransfer (~line 1099), direction 1 (local->host) calls `syncPages(pg, 1)` -> flush() ->
  vkQueueSubmit + vkWaitForFences(~0) under mutex m_: a full GPU round trip per capture.
- The render-target read path (~lines 1555-1652, FEAT-RD47) already avoids this: if recording_, it starts an async copy
  (startRtAsync), and if not complete uses the last host data with bounded staleness (handleRtAsyncNotReady, rtStale_ by rangeKey).

## Change
1. Add a private helper `bool syncPagesBoundedStale(const PageSet &need, uint32_t rangeKey)` that does what lines
   ~1555-1643 do for a PageSet `need` (dirty = (gpuColor_|gpuZ_) & need; if none: return true; the !useAsyncRt branch
   -> syncPages(dirty, 1); the async branch exactly as the existing RT code: completeRtAsync(false) / handleRtAsyncNotReady /
   !recording_ -> syncPages / startRtAsync(toCopy) ...). It must be called with m_ already held. Do NOT change the
   existing RT function; copy its logic. Use the same useAsyncRt condition (asyncRtWanted() && asyncOk_ && !asyncPending_ && !compare_ && !ref_).
2. In BeginTransfer, ONLY for `dir == 1u` (pure local->host; dir 2 stays as is): if env `PS2X_L2H_ASYNC` is not "0"
   (read once, default ON), call syncPagesBoundedStale(pg, key) instead of syncPages(pg, 1), with
   key = 0x80000000u | ((bb.sbp & 0x3FFFu) << 16) | ((rw & 0xFFu) << 8) | (rh & 0xFFu) (high bit keeps it apart from RT keys).
3. Counters + one log line per second (only when env PS2X_L2H_LOG=1): `[l2h] calls=%u async=%u stale=%u syncs=%u`
   (calls = dir-1 transfers, async = took the bounded-stale path, stale = returned without fresh data, syncs = blocking syncPages).

## Acceptance (Claude checks)
- Only this file changed; dir 0/2 behaviour unchanged; RT function untouched; switch PS2X_L2H_ASYNC=0 restores old behaviour.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task STUDIO1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK STUDIO1 FINISHED ===` (or `=== TASK STUDIO1 BLOCKED ===`) on its own line.
