Task T200b

Removed the out-of-scope `[barsdraw]` logging block (`if (s_barsLogOn) // FIX-T199d // FIX-T199e`, lines 12087-12114) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` after `++g_rdGpu.frames;` and replaced it with:
`// FIX-T200b: [barsdraw] block removed (out of scope; replaced by [barsrd])`

No other code, headers, or CMake files were modified. No build or game run was performed.
STATUS: DONE
