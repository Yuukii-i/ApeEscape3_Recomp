Task T125

- Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (only file modified; no headers touched).
- In the `anchor == 0 && b.scissor != 0ull` scissor block (line 4541), defined:
  `const bool offGame = uiTag != 26u && (minX + lselOffset >= fbW - 0.5f || maxX + lselOffset <= 0.5f); // FIX-T125`
- Added `!offGame &&` to the `// FIX-T124` `else if` condition (line 4554) so off-game-screen batches (excluding `uiTag == 26u`) fall through to the original `mapX` scissor mapping.
- Confirmed that `minX` and `maxX` are computed via `batchBounds(b, minX, maxX, minY, maxY)` at lines 4396-4397, prior to the vertex remap loop at lines 4526-4530.
- Did not build, run the game, or commit.

STATUS: DONE
