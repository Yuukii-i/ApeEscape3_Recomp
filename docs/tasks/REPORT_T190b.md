Task T190b

## Summary
Fixed the 3-argument call to `logT182DofBatch` in the `deferred2d` loop in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (line 10772) by passing `"deferred"` as the 4th (`fate`) argument, marked with `// PROBE-T190`.

## Checks
- Checked `draw2dUntil` (lines 8548-8790) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: all 16 `logT182DofBatch` calls there already pass 4 arguments.
- Checked `emit2dBatch` (lines 8109-8511) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: both `recordCsDraw2d` calls (lines 8157 and 8481) already pass 4 arguments.
- Build/game/commit were not run per task instructions.

STATUS: DONE
