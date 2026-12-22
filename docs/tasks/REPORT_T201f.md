Task T201f

## Changes Implemented
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`// FIX-T201f`):
   - Updated the cutscene signal check to require both volatile byte reads of guest RDRAM via `ps2xEeRdram()` to be non-zero: `cutByte` at `0x74B226u` and `cutByte2` at `0x6493C0u` (`cutsceneActive = (rdram != nullptr && cutByte != 0u && cutByte2 != 0u)`).
   - Updated the `PS2X_BARS_LOG=1` change-only `[cutsig]` log to track and log both bytes (`[cutsig] active=%d b74b226=%d b6493c0=%d\n`, capped at 200 lines).
   - Added static `s_barsRows` reading `PS2X_BARS_ROWS` once (clamped to `0..120`, defaulting to `48u`), setting `lbSigY0 = s_barsRows` and `lbSigY1 = 448u - s_barsRows` so bars cover `[0, N)` and `[448-N, 448)`, and updated `needTop`/`needBot` to `(cy0 > 0.0f && rTp < rh)` and `(cy1 < fbH && rBt > 0)` so `0` disables bar draws while any `1..120` draws.
   - Preserved `PS2X_RD_BARS=0` gating via `s_rdBarsOn`.
2. No headers or CMake files were modified; no build, game run, or commit was performed.

STATUS: DONE
