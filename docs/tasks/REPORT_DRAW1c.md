Task DRAW1c

Implemented both fixes in `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp`:

1. `drawLookupOrAllocRenderState` (lines 49901-49905):
   - Extracted `const uint32_t block = drawPktAllocTailQwc(rdram, ctx, runtime, pktBufState, 6u);` before `WRITE32(p10 + off, block);` with a comment noting `WRITE32` evaluates its value argument twice, preserving the order: key copy write, allocation, `p10` write, `p14` write.
2. `drawBuildMaterialAndPassPacket` (line 50272):
   - Replaced `const uint32_t vif1 = (qwc2M1 != 0u) ? ((qwc2M1 << 16) | 0x6C0001CAu) : 0u;` with `const uint32_t vif1 = (qwc2M1 << 16) | 0x6C008000u; // NATIVE-DRAW1C (3BBF80)`.
   - Left `drawBuildObjectHeaderPacket` (`0x6C0001CAu` at line 50651) untouched as instructed.
3. Audit of DRAW1 code (lines 48985-51477):
   - Checked all `READ*` and `WRITE*` macro calls in the DRAW1 helpers and `drawSetup_native`. No other `READ`/`WRITE` macro had an address or value argument with a side effect.

STATUS: DONE
