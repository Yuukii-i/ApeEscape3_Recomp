Task DRAW1

Implemented the native material and pass setup routine `drawSetup_native` (`0x003BBB50`) and its wrapper/console/A-B integration in `.cpp` files only (marked `// NATIVE-DRAW1`, no headers modified).

## Files Modified
- [ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp):
  - Added `g_nativeDraw` (default `false`; enabled by `PS2X_NATIVE_DRAW=1`) and atomic telemetry counters (`g_nativeDrawCalls`, `g_nativeDrawNative`, `g_nativeDrawFallback`, `g_nativeDrawFallbackReasons`, `kNativeDrawFallbackNames`).
  - Added `static inline` C++ helpers for the `0x3BBB50` call tree (`drawPktAllocTailQwc`, `drawPktGetWritePtr`, `drawPktSetWritePtr`, `drawMatInsertBefore`, `drawMatPromoteBefore`, `drawRenderInsertBefore`, `drawRenderPromoteBefore`, `drawAllocAndInitDrawCmd`, `drawLookupOrAllocRenderState`, `drawEmitDmaVifHeader`, `drawMat4Copy`, `drawBuildCameraViewPacket`, `drawMapFormatId`, `drawEmitMatStateCmd`, `drawBuildMaterialAndPassPacket`, `drawVec4AddAndNormalize3`, `drawBuildLightingPacket`, `drawBuildLightListPacket`, `drawBuildObjectHeaderPacket`, `drawBuildDrawObjVu1Packet`).
  - Added `drawSetup_native`, `drawSetup_wrapper`, and installed `drawSetup_wrapper` at `0x003BBB50u` in `ps2xNativeModelInstall`.
- [dev_console.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp):
  - Added `draw on|off` command to toggle `g_nativeDraw`.
  - Added 5-second periodic `[draw] calls=%llu native=%llu fallback=%llu top=(...)` telemetry logging with the three most common fallback reasons.
- [lean_ab.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp):
  - Added `{0x003BBB50u, &drawSetup_native, false}` to `kNativeAb` (RAM compared outside the dead stack frame, scratchpad compared normally).
  - Saved/disabled/restored `g_nativeDraw` in `ps2xLeanAbRun`.

## Fallback Paths (Not Ported Directly)
1. **Resume entries (`ctx->pc != 0x003BBB50u`)**: Tested in `drawSetup_wrapper` before entering `drawSetup_native`; routed to `g_prevDrawSetupFn` (reason `"resume"`).
2. **Null `runtime` (`runtime == nullptr`)**: Tested at entry to `drawSetup_native` before any RAM write; routed to `g_prevDrawSetupFn` (reason `"null_runtime"`).
3. **Unknown jump-table target in `0x3BD238` (`bd238_jt`)**: For `0 < *(matDesc + 0x24) < 36`, known targets (`0x3BD280`, `0x3BD288`, `0x3BD290`, `0x3BD298`, `0x3BD2A0`) are handled inline; any other target invokes `runtime->lookupFunction(0x003BD238u)` with guest registers/temp stack set up (reason `"bd238_jt"`).
4. **Morph/blend animation in `0x3BCC50` (`*(objMeshData + 0x00) != 0`)**: Invokes `0x3B9E20` -> `0x3B9D78` and `0x3BD3E0` (unknown callee outside `ee_gfx_decomp.cpp`); calls `runtime->lookupFunction(0x003BCC50u)` with guest registers/temp stack set up (reason `"morph_anim"`).
5. **UV/texture matrix animation in `0x3BCC50` (`*(objMeshData + 0x10) != 0`)**: Invokes `0x3B9E20` -> `0x3B9D78` and `0x41D490`/`0x41D3D8`/`0x42B320` (unknown callees outside `ee_gfx_decomp.cpp`); calls `runtime->lookupFunction(0x003BCC50u)` with guest registers/temp stack set up (reason `"uv_anim"`).

## Cycle Accounting Estimate
- Estimated executed original instructions (`estInsns`) along the taken path (base entry + hash/bucket traversal on hit, or `3B7950`/`3B7A00`/`3AFC28` + `3BB8E8`/`3BBDC8`/per-item `3BBF80`+`3BC278`+`3BC770`+`3BCC50` counts on miss) and charged `((estInsns * 10u) >> 2)` guest cycles (2.5 cycles/instruction, i.e., 10 cycles per 4 instructions) via `g_acctPending` and `ps2DcallFlushAcct(runtime)`.

## Verification Note
- Not built or run per task rules (file tools only, no terminal commands).

STATUS: DONE
