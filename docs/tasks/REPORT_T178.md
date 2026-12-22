Task T178

## Changes
- [ps2_vif1_interpreter.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_vif1_interpreter.cpp):
  - Included `<deque>` and declared `extern std::atomic<uint32_t> g_rdKickSerial;` near the top (`PROBE-T178`).
  - Added `t178CsLogOn()` (`PS2X_CSLOG=1` read once), `T178CopyRec`, `s_t178Mtx`, `s_t178Queue` (cap 4096, drop oldest), `s_t178SeqIdx`, forward-declaration of `t177HasCopy`, `t178PushCopy()`, and non-static global `bool ps2xT178PopCopy(uint32_t *idx, uint32_t *serialAtSubmit, uint32_t *isPipe)` before first use.
  - In `case VP_GIF2:` (after `::ps2xVu1FlushPath1()` and before `vpGif2Cb` submission), if `t178CsLogOn()` and `t177HasCopy(ev.p, ev.n)`, push `{seqIdx++, g_rdKickSerial.load() & 0x3FFFFFFFu, 1u}`.
  - In the non-pipe direct submit (`else` branch of `if (vpOn)`), if `t178CsLogOn() && !truncated && t177HasCopy(data + pos, qwCount * 16u)`, push `{seqIdx++, g_rdKickSerial.load() & 0x3FFFFFFFu, 0u}`.
- [gs_frontend.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp):
  - Declared `extern bool ps2xT178PopCopy(uint32_t*, uint32_t*, uint32_t*);` near the top (`PROBE-T178`).
  - Extended `T170BoundRow`, `t170RecordBoundLocked`, and `t170FlushBoundsLocked` (`logs/cs_bounds.csv` header and row output) with `t178_idx,t178_submit_serial,t178_is_pipe,t178_diff` (writing empty values when `ps2xT178PopCopy` returned false or for non-pausefix-copy rows).
  - In the pausefix copy branch (`if (isCopyBoundary)` -> `if (bIdx != s_rdLastCopyBIdx)` -> `if (s_rdPauseFixOn)`), when `t164CsLogEnabled()`, called `ps2xT178PopCopy` once per copy candidate and computed `t178Diff = static_cast<int64_t>(subSer) - static_cast<int64_t>(bSerial)`.

## Notes
- Not built or run (per task instructions: DO NOT run the game, build or commit).

STATUS: DONE
