# Task KBM3b - fix link error of ps2xKbmViewOverride

Implement this now. Edit ONLY PS2Recomp/ps2xRuntime/src/lib/Kernel/Stubs/Pad.cpp. No headers.
Use ONLY file read and file edit tools; NEVER run any terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit.

## Problem
Link error: free_cam.cpp declares `extern bool ps2xKbmViewOverride(uint8_t *, float *, float *);` but Pad.cpp line ~240
defines it as `bool ps2xKbmViewOverride(uint8_t *rdram, float eye[3], float fwd[3])`. MSVC mangles array parameters as
`float * const`, so the names differ (?..YA_NPEAEQEAM1@Z vs ?..YA_NPEAEPEAM1@Z).

## Change
In Pad.cpp change ONLY that definition line to `bool ps2xKbmViewOverride(uint8_t *rdram, float *eye, float *fwd) // FEAT-KBM3b`.
Nothing else.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task KBM3b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK KBM3b FINISHED ===` (or `=== TASK KBM3b BLOCKED ===`) on its own line.
