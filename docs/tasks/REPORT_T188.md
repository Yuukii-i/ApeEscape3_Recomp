Task T188

## Changes Made
Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`.cpp` only, no headers modified), marked `// PROBE-T188`:

1. **Bitmask env helper**:
   - Added `t188Mask()` reading `PS2X_T188` once via `ps2xLoadConfig()` + `std::getenv("PS2X_T188")` + `std::strtoul(..., 0)`.
   - Added `rdDofNative2dOn()` returning `rdDofNativeOn() && ((t188Mask() & 8u) == 0u)`.

2. **`execDofCopy` probe bits (1, 2, 4)**:
   - Bit `1`: `execDofCopy` returns immediately at entry (`if ((t188Mask() & 1u) != 0u) return;`); callers still consume and skip drawing the batch.
   - Bit `2`: `execDofCopy` skips only the backbuffer snapshot (`copyBackbufferToTexture`) while blits still run from `s_dofSTexId`.
   - Bit `4`: `execDofCopy` skips only `rdgfx::blitTextureRegion(...)` calls while the backbuffer snapshot still runs.

3. **2D sites probe bit (8)**:
   - Switched all 2D DoF checks in `emit2dBatch`, `draw2dUntil`, and the `deferred2d` loop from `rdDofNativeOn()` to `rdDofNative2dOn()`, so when bit `8` is set all DoF batches are skipped (`skip-dof` / T144 behavior) with no T181 handling at the rd 2D sites while leaving the GS frontend untouched.

4. **`[dof]` log lines**:
   - Appended `t188=0x%x` (`t188Mask()`) to all `[dof]` 300-frame log lines in `ps2xRdDraw`.

## Notes
- Per task instructions, the game was not built, run, or committed.

STATUS: DONE
