Task BENCH1

## Summary of Changes

### 1. [free_cam.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/free_cam.cpp)
- Lines 306-336: Added `ps2xFreeCamHoldPose(bool on, const float pos[3], const float fwd[3])` under `s_fcMutex`. When `on` is true, sets `s_fc.active = true` and `s_fcActiveAtomic`, calls `initAnglesFromVec(s_fc, pos, fwd, 1.0f)` to set `s_fc.pos`, `yaw`, `pitch`, and `fwd`, and clears `rmbDown`, all `key*` flags, `mouseDx`, `mouseDy`, `wheelSteps`, and `hasLastStep`. When `on` is false, sets `s_fc.active = false` and `s_fcActiveAtomic` and clears the same input/step flags.
- Lines 338-350: Added `ps2xFreeCamGetGameCamera(float eye[3], float fwd[3])` under `s_fcMutex`, copying `s_fc.remEye` and `s_fc.remFwd` and returning `s_fc.cameraSeen`.

### 2. [dev_console.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp)
- Lines 6-32: Added `<algorithm>` and `<windows.h>` (with `NOMINMAX` and `WIN32_LEAN_AND_MEAN`) and `extern` declarations for `ps2xFreeCamHoldPose` and `ps2xFreeCamGetGameCamera`.
- Lines 195-226: Added `PendingBench`, `BenchPhase`, and file-scope statics (`s_benchSavePending`, `s_benchStartPending`, `s_benchRunning`, `s_benchMutex`, `s_pendingBench`, `s_benchPhase`, `s_benchMonkeys`, `s_benchMeasureSec`, `s_benchWarmupSec`, `s_benchPhaseStart`, `s_benchLastFrame`, `s_benchFrameMs`, `s_benchStartThreadTicks`, `s_benchStartProcTicks`).
- Lines 435-568: Added `benchFiletimeToU64`, `benchReadThreadCpuTicks`, `benchReadProcCpuTicks`, `startBenchMeasure`, `handleBenchSave`, and `updateBenchOnGameFrame`.
- Lines 1230-1369: Added `bench` command parsing in `executeCommandLine` (`bench save` and `bench [monkeys=30] [seconds=10] [warmup=5]`, supporting both `key=value` and positional arguments, busy check, and loading `logs/bench_spot.txt`).
- Lines 1546-1586: Added game-thread handling for `s_benchSavePending` and `s_benchStartPending` inside `processPerFrameDevCommands`.
- Line 1765: Called `updateBenchOnGameFrame(rdram)` inside `devConsoleAreaUpdateWrapper` right after `processPerFrameDevCommands(rdram, runtime)`.

## Mechanism Reuse
- **Teleport**: Reused `s_pendingTp`, `s_tpMutex`, and `s_tpPending` in `processPerFrameDevCommands`, which runs `findPlayerObject` and applies the 6-frame `s_tpWriteFramesLeft` write to player feet offsets and `kPlayerPosAddr1`/`kPlayerPosAddr2`.
- **Spawn**: Reused `s_spawnSeq = 0u`, `PendingSpawn` (`isMonkey = true`, `autoName = true`, `distance = kDefaultSpawnDistance`), `s_spawnQueue`, `s_spawnMutex`, and `s_spawnPending`.
- **Wait & Measurement**: Reused `s_spawnPending` and `s_spawnState` to detect when the spawn queue drains, `devConsoleAreaUpdateWrapper` for once-per-game-frame timing (`std::chrono::steady_clock` deltas stored in pre-reserved `s_benchFrameMs`), Windows `GetThreadTimes(GetCurrentThread())` and `GetProcessTimes(GetCurrentProcess())` for CPU ms/frame, and `scanLiveMonkeys(rdram, nullptr)` (used by `handleCountCommand`) for the live monkey count.
- **Not directly reusable**: `executeCommandLine` runs on `commandThreadLoop` without `rdram` or game-thread-only `s_spawnSeq`, so `bench save` and `bench` startup hand off via atomics/mutex to `processPerFrameDevCommands` on the game thread.

## Verification
- Not built or run (per task rules).

STATUS: DONE
