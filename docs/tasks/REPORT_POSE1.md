Task POSE1

## Summary of Changes (`// NATIVE-POSE1`)

1. **`PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp`**
   - Implemented `samplePose_native(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime)` for `0x003AAFA8` using static inline helpers (`poseFindKeyframe`, `poseUnpackS16Vec4Norm`, `poseUnpackS16Vec4Scaled`, `poseSampleSingleKeyframeToMem`, `poseSampleKeyframeToLocal`, `poseVec4Lerp`, `poseQuatSlerpOrNlerp`) with local variables, no `PS2_DCALL`, no guest stack frames on the fast path, and the exact same `READ*`/`WRITE*`, `FPU_*`, `PS2_V*`, and SSE operations as the `_decomp` implementations.
   - Hoisted per-pose constants (`hdr` fields, `0x007202xx` constants, and `0x00720268` / `0x00720248` dispatch targets) before the loop when `out` is in scratchpad or does not overlap `[hdr, hdr+0x70)` / `[0x00720240, 0x007202B0)`.
   - On the `0x003AC370` trig path (`abs(dot) < slerpThresh`), lowered `sp` below `entrySp`, wrote the second quaternion to guest scratch stack, suppressed checkpoints via `g_ps2xSuppressCheckpoint` (saving and restoring its previous value), called `sub_003AC370_decomp`, and restored `sp` and `ra` before continuing natively.
   - Preserved `r2` across `n == 0`, `kf == 0`, and `hdr == 0` cases; left `sp`, `ra`, `s0-s7`, `gp`, `fp`, `f20-f31` unchanged; set `ctx->pc = entryRa`.
   - Added `g_nativePose` (default `false`, enabled by `PS2X_NATIVE_POSE=1`), telemetry counters (`g_nativePoseCalls`, `g_nativePoseChannels`, `g_nativePoseTrig`), and `samplePose_wrapper` installed at `0x003AAFA8` only inside `ps2xEeGfxDecompInstall`.

2. **`PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp`**
   - Added `pose on` / `pose off` commands to toggle `g_nativePose` at runtime and log `[pose] native=0|1`.
   - Added a 5-second rate-limited log while `g_nativePose` is on: `[pose] calls=N channels=M trig=K`.

3. **`PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp`**
   - Added a second static table `kNativeAb[]` with `{0x003AAFA8u, &samplePose_native}` and `compareNativeResult` checking `pc`, `r2`, `r16-r23`, `r28-r31`, `f20-f31`, the whole scratchpad, and all RAM except `0x1000` bytes below entry `sp`, while counting other register differences in `scratchregs`.
   - Logged `[leanab] native pc=0x%08x cap=%u table=%.1fns native=%.1fns ratio=%.2f diff=%u scratchregs=%u` and up to 8 real differences, using the same 9-round undo-based timing method as existing `kLeanAb` entries.

## Guest Time Accounting (`g_acctPending`)
- **Found**: In `ps2_dcall.h` and `ps2_dcall.cpp`, generated code and `_decomp` functions do not touch `g_acctPending` directly; instead, each `PS2_DCALL` (and `dispatchGuestBranch`) adds `kPs2DcallDispatchCycles = 8u` to `g_acctPending` and flushes via `ps2DcallFlushAcct(runtime)` (`runtime->eeScheduler().accountCycles(p)`) whenever `g_acctPending >= 256u`.
- **Chosen**: With ~4900 nested guest calls across 390 channels (~12.56 calls/channel * 8 cycles = ~100.5 cycles/channel), `samplePose_native` adds `static_cast<uint32_t>(n) * 100u` to `g_acctPending` and calls `ps2DcallFlushAcct(runtime)` if `g_acctPending >= 256u`.

STATUS: DONE
