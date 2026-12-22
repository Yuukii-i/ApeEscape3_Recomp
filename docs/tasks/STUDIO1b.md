# Task STUDIO1b - count why the TV-capture read-back still blocks

Implement this now. Edit ONLY PS2Recomp/ps2xRuntime/src/lib/gs/ps2_vk_gs_backend.cpp. No headers.
Use ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit.
Mark every changed/added line `// PROBE-STUDIO1b`. Probe only: do NOT change any behaviour.

## Ground truth (log play_1221_1755/1821)
STUDIO1's `[l2h]` line shows ~44 local->host calls/s, all `async`, `stale=0`, and `syncs` == calls: every call still does a
blocking syncPages. EE samples still wait ~20% in std::mutex lock inside sceGsExecStoreImage (GSVulkanBackend::ConsumeLocalToHostBytes locks m_).

## Add (all counters reset with the existing once-per-second `[l2h]` print, extend that line)
In syncPagesBoundedStale count which branch ran: `noAsync` (useAsyncRt false) plus why: `aOk0` (!asyncOk_), `aPend` (asyncPending_),
`cmpRef` (compare_ || ref_), `rtOff` (!asyncRtWanted()); `notRec` (the !recording_ -> syncPages branch); `startFail`
(startRtAsync false); `doneNow` (completeRtAsync(false) true right after start); `pendDone` (rtAsyncPending_ at entry and completed);
`forced` (handleRtAsyncNotReady returned true).
Timing with __rdtsc, reported in ms per second (calibrate ticks/ms from steady_clock between prints):
`btMs` = total time inside BeginTransfer for dir==1 (including its lock wait), `lkMs` = time ConsumeLocalToHostBytes waits
to acquire m_ (measure around the lock_guard), `cnMs` = total time in ConsumeLocalToHostBytes.
Also print which thread called BeginTransfer dir==1 the most: count calls where std::this_thread::get_id() equals the id seen at the
first ConsumeLocalToHostBytes call (`sameThr`) vs not (`otherThr`).
New line format (one line): `[l2h] calls= async= stale= syncs= noAsync= aOk0= aPend= cmpRef= rtOff= notRec= startFail= doneNow= pendDone= forced= btMs=%.1f lkMs=%.1f cnMs=%.1f sameThr= otherThr=`

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task STUDIO1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK STUDIO1b FINISHED ===` (or `=== TASK STUDIO1b BLOCKED ===`) on its own line.
