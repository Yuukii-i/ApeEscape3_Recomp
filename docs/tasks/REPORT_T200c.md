Task T200c

Updated letterbox copy detection in both `.cpp` files (marked `// FIX-T200c`):
1. `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` (T199e block, lines 4693-4709): removed the `isDispFbp` check and replaced it with `psm == 0` (`((b.tex0 >> 20) & 0x3Full) == 0u`), `(tbp0 >> 5) != bFbp`, `x0 <= 1.0f && x1 >= fbW - 1.0f`, and both-edge crop `y0 >= 8.0f && y0 <= 96.0f && y1 <= fbH - 8.0f && y1 >= fbH - 96.0f` (`fbW = 512.0f`, `fbH = 448.0f`), preserving bit 57 marking, `keepBatch = true`, `rd78Why`, and `PROBE-T200` logs.
2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`drawLetterboxBarsIfCopy`, lines 8311-8323): removed the `ps2xRdHasDisplayFbp() / ps2xRdIsDisplayFbp(dstFbp)` check, added `((b.tex0 >> 20) & 0x3Full) != 0ull` rejection, and updated the vertical crop test to `y0 < 8.0f || y0 > 96.0f || y1 > fbH - 8.0f || y1 < fbH - 96.0f` while keeping `fbH`, `PROBE-T200` counters, `PS2X_RD_BARS=0` gating, and black rectangle drawing unchanged.

No headers or CMake files were modified. No build, game run, or commit was performed.
STATUS: DONE