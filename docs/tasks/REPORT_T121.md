Task T121

## Summary
Added the temporary `PROBE-T121` diagnostic to [ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp) (all added/modified lines marked `// PROBE-T121`), with no header changes, no commits, and no game/shell execution.

## Changes
- Added `#include <filesystem>` and atomic probe state/helpers (`isCullProbeEnabled()`, `tickCullProbe()`) inside the anonymous namespace in [ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp#L2910-L2963).
- Probe is inactive (no file checks, no forcing, no log output) unless `PS2X_CULLPROBE=1`.
- When `PS2X_CULLPROBE=1`:
  - `tickCullProbe()` re-checks `logs/cull_force.flag` (Force A) and `logs/sphere_force.flag` (Force B) at most once per second using `std::chrono::steady_clock` and atomic CAS, storing flags in `g_probeForceA` / `g_probeForceB`.
  - Logs `[cullprobe] aabb calls=%llu r0=%llu r1=%llu r2=%llu sphere calls=%llu miss=%llu forceA=%d forceB=%d\n` via `ps2xSafeLog` (already declared at global scope on line 22) about every 2 seconds.
- In `sub_003BA898_decomp` (`testFrustumAabb`, `0x003BA898`): counts `aabb calls`, `r0` (even when forced), `r1`, and `r2`; when Force A is on, skips the early `return 0` after VU0 microprogram `0x4B0` and falls through to the second test (`0x348`, returning 1 or 2).
- In `sub_003C1D18_decomp` (`testSphereAabb`, `0x003C1D18`): at `resume_after_sub` (before returning), counts `sphere calls` and `miss` (`hit == 0`), and when Force B is on, forces `hit = 1` while keeping all other side effects and stack/register restoration intact.

## Registration & Other Visibility/Culling Functions
- **Recompiled (non-decomp) callers with `PS2X_EEDC=1`:** Yes, both `0x003BA898u` (`sub_003BA898_decomp`) and `0x003C1D18u` (`sub_003C1D18_decomp`) are in `g_entries` ([ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp#L47411-L47412)), neither is marked `experimental`, and `ps2xEeGfxDecompInstall` registers both at their guest addresses via `rt.replaceFunction(e.addr, ...)` when `PS2X_EEDC=1`. Any caller dispatching through `PS2Runtime`'s function table will execute these decomp functions.
- **Other visibility/intersection functions noticed in `ee_gfx_decomp.cpp`:**
  - `0x003C1E70` (`sub_003C1E70_decomp`, `testAabbPlane`)
  - `0x003C2008` (`sub_003C2008_decomp`, `testAabbPlaneWithMargin`)

## Verification
- Not built or executed (per task instructions: no shell commands, do not run the game). Verified edits by reading back modified sections of [ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp).

STATUS: DONE
