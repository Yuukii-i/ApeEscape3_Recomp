Task T180

## Lines changed
- `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc`:
  - Line 6615: added `static thread_local std::vector<uint8_t> t_capSubmit; // FIX-T180` in `namespace vu1func`.
  - Lines 6741-6743: in `vu1FuncExec`, cleared `t_capSubmit` when `capture != nullptr` and computed `runPrefix = (scene::on() && ::ps2xRdActive()) ? 32u : 0u;`.
  - Lines 6764-6768: in the contiguous branch, appended `gif.data() .. gif.data() + expect` to `t_capSubmit` alongside `capture`.
  - Lines 6787-6792: in the per-kick loop, appended `gif.data() + k.first - runPrefix` with length `k.second + runPrefix` to `t_capSubmit` while keeping `capture` prefix-free.
- `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp`:
  - Lines 3829-3830: switched PERF-VNC submission from `s_vncCapF` to `vu1func::t_capSubmit` (when non-empty); kept `s_vncCapE != s_vncCapF` comparison unchanged.

## Step 4 (other `vu1FuncExec(..., &capture, ...)` callers)
Checked `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp` (only translation unit containing `static bool vu1FuncExec` from `vu1_func.inc`):
- Line 3826 (`PERF-VNC`, `&s_vncCapF`): submits to GS — updated to submit `vu1func::t_capSubmit`.
- Line 3891 (`nullptr`): no capture.
- Line 4611 (`PERF-V1M` fuzz probe, `&capFunc`): only compares `capExact` vs `capFunc`, does not submit to GS — left unchanged.
- Line 4820 (`PERF-V1P` fuzz-seq probe, `&capFunc`): only compares `capExact` vs `capFunc`, does not submit to GS — left unchanged.
- Line 5285 (`PS2X_VU1_REPLAY_FUNC`, `&cap`): only compares `cap` against recorded `gifRec`, does not submit to GS — left unchanged.

STATUS: DONE
