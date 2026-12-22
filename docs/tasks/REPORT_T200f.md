Task T200f

## Summary
Added `PROBE-T200f` logging to `GS::buildPresentationRequestUnlocked` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (lines 3470-3535).

## Details
- Gated behind `PS2X_BARS_LOG=1` (cached via function-local `static const bool`).
- Tracks previous `(pmode, smode2, dispfb1, display1, dispfb2, display2, bgcolor)` values using function-local statics.
- When any value differs from the previous call (or on the first call), logs up to 400 lines total with `[dispreg] tick=%llu pmode=%llx smode2=%llx fb1=(fbp=%x fbw=%u psm=%u dbx=%u dby=%u) d1=(dx=%u dy=%u magh=%u magv=%u dw=%u dh=%u) fb2=(...) d2=(...) bg=%llx` using the specified DISPFB and DISPLAY bitfield decodes.
- No headers or CMake files were modified, and no build or run was performed.

STATUS: DONE
