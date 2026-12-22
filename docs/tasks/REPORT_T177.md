Task T177

## Changes
- [ps2_vif1_interpreter.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_vif1_interpreter.cpp):
  - Lines 2723-2825: Added `PROBE-T177` extern `ps2xRdGetCsvFrame()`, `s_t177On` (`PS2X_CSLOG=1` read once), file-static counters `s_t177Mscal` and `s_t177Direct`, `t177HasCopy()` GIF packet scanner (PACKED A+D TEX0_1/TEX0_2 == `0x664020000ull`, REGLIST/IMAGE skip with bounds checks), and `t177LogCopy()` (`logs/cs_vifcopy.csv`, open once, header once, flush every 64 rows).
  - Line 3163: Increment `s_t177Mscal` before dispatch at `VIF_MSCAL` / `VIF_MSCALF`.
  - Line 3231: Increment `s_t177Mscal` before dispatch at `VIF_MSCNT`.
  - Line 3349: Increment `s_t177Direct` at `VIF_DIRECT` / `VIF_DIRECTHL`.
  - Lines 3402-3403: Scan non-truncated, non-continuation `DIRECT`/`DIRECTHL` payloads with `t177HasCopy()` and log via `t177LogCopy(vpOn)`.

## csv_frame linkage
- Not built (per task instructions: DO NOT run the game, build or commit).
- Verified in [rd_view.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp#L11375-L11378) that `uint32_t ps2xRdGetCsvFrame()` is defined with C++ linkage matching `extern uint32_t ps2xRdGetCsvFrame();`.

STATUS: DONE
