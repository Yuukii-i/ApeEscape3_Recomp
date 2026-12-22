Task DRAW1b

## Summary
Updated all NATIVE-DRAW1 helper functions in `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` that use `READ*`/`WRITE*` macros (or call helpers that do) to take `uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime` as their first three parameters, and updated all 30 call sites in the helpers and `drawSetup_native`.

## Helpers Changed
| Helper | Change | Call sites updated |
| --- | --- | --- |
| `drawPktAllocTailQwc` | Added `R5900Context *ctx, PS2Runtime *runtime` | 9 |
| `drawPktGetWritePtr` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawPktSetWritePtr` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawMatInsertBefore` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawMatPromoteBefore` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawRenderInsertBefore` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawRenderPromoteBefore` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawAllocAndInitDrawCmd` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawLookupOrAllocRenderState` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawEmitDmaVifHeader` | Added `R5900Context *ctx, PS2Runtime *runtime` | 7 |
| `drawMat4Copy` | Added `R5900Context *ctx, PS2Runtime *runtime` | 2 |
| `drawBuildCameraViewPacket` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawEmitMatStateCmd` | Added `R5900Context *ctx, PS2Runtime *runtime` | 1 |
| `drawVec4AddAndNormalize3` | Added `PS2Runtime *runtime` | 1 |
| `drawBuildLightingPacket` | Added `PS2Runtime *runtime` | 1 |

Total call sites updated: 30.

## Other Compile Faults Fixed
Reviewed all NATIVE-DRAW1 code in `ee_gfx_decomp.cpp` (lines 48985–51477); no other compile errors (undeclared names, argument mismatches, missing casts, unused/misspelled variables, or missing forward declarations) were found.

## Notes / Logic Doubts (Not Changed)
- `drawEmitMatStateCmd` uses `FAST_READ32(0x7215C0u)` while nearby constant reads use `READ32(...)`; left unchanged as requested.

STATUS: DONE