Task T201e

## Changes Implemented
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`// FIX-T201e`):
   - Replaced the T201d `[0x635530]` / vtable `0x006ADE10` / `+4` cutscene-signal check with a volatile byte read of guest RDRAM at `0x74B226u` via `ps2xEeRdram()`: `cutsceneActive = (rdram != nullptr && cutByte != 0u)`.
   - Updated the `PS2X_BARS_LOG=1` change-only `[cutsig]` log to report `active=%d byte=%d` (logging `cutByte` instead of `cutObj`, capped at 200 lines).
   - Preserved `ps2xEeRdram()`, last-in-frame bar drawing, and `PS2X_RD_BARS=0` gating via `s_rdBarsOn`.
2. No headers or CMake files were modified; no build, game run, or commit was performed.

STATUS: DONE
