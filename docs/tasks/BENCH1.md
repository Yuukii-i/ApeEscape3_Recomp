# Task BENCH1: repeatable in-game benchmark command (implement this now)

FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp and PS2Recomp/ps2xRuntime/src/lib/dev/free_cam.cpp. NO header changes (declare cross-file functions with `extern` in the .cpp that uses them). DO NOT build, DO NOT run the game, no git. You have no search tool: use the line numbers given. Mark changed lines `// DEV-BENCH1`.

## Goal
Speed runs differ because camera, player spot and monkey spots change. `bench` makes one run repeatable and prints one result line.

## A. free_cam.cpp
Add `void ps2xFreeCamHoldPose(bool on, const float pos[3], const float fwd[3])`: under s_fcMutex, when on: set s_fc.active = true (and s_fcActiveAtomic), copy pos into s_fc.pos, set yaw/pitch from fwd with initAnglesFromVec (line 67, using pos as eye), clear all key flags, mouse deltas and wheel; when off: active = false (same as ps2xFreeCamToggle off, line 213). Add `bool ps2xFreeCamGetGameCamera(float eye[3], float fwd[3])` returning s_fc.remEye/remFwd and s_fc.cameraSeen (camHook line 116-122 fills them while free cam is off).

## B. dev_console.cpp commands (command parser: see `if (cmd == "tp")` line 837, `spawn` line 1036)
1. `bench save`: read the player position (kPlayerPosAddr1, line 53) and ps2xFreeCamGetGameCamera; write them as 9 floats on one line to `logs/bench_spot.txt`; log `[bench] saved pos=... eye=... fwd=...`.
2. `bench [monkeys=30] [seconds=10] [warmup=5]`: load logs/bench_spot.txt (log and stop if missing). Then, in order, using the existing mechanisms:
   - teleport the player to the saved position exactly like `tp x y z` does (line 837 and the apply code around lines 1270-1310);
   - call ps2xFreeCamHoldPose(true, eye, fwd) so the camera stays fixed;
   - set s_spawnSeq = 0 (used at line 1566) and queue `monkeys` monkey spawns exactly like `spawn monkey` with auto name and default distance (lines 1072-1085);
   - wait until the spawn queue is empty, then `warmup` seconds, then measure for `seconds`.
3. Measurement, done inside devConsoleAreaUpdateWrapper (line 1394; it runs on the game thread once per game frame): count frames (calls of the wrapper), record each frame's wall time (steady_clock delta between calls), and at start/end read GetThreadTimes(GetCurrentThread()) (user+kernel) and GetProcessTimes(GetCurrentProcess()). At the end log ONE line:
   `[bench] monkeys=N live=L frames=F secs=S fps=X game_cpu_ms=A proc_cpu_ms=B frame_ms_p50=C p95=D max=E` where game_cpu_ms and proc_cpu_ms are per frame, L is the live monkey count the existing `count` command reports (line 964). Then release the camera (ps2xFreeCamHoldPose(false,...)). Monkeys stay.
4. `bench` while one is running: log `[bench] busy` and ignore. Keep all state in file-scope statics; no allocations per frame (reserve the frame-time vector at start).

## Report
Write docs/REPORT.md: exact lines added, how teleport/spawn/wait were reused, anything you could not reuse.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task BENCH1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK BENCH1 FINISHED ===` (or `=== TASK BENCH1 BLOCKED ===`) on its own line.
