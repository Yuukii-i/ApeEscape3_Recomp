Task DRAW1d

## Change Applied
- File: `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` (line 50755)
- Fixed swapped arguments in `drawBuildDrawObjVu1Packet`'s call to `drawBuildMaterialAndPassPacket`:
  - Before: `pkt = drawBuildMaterialAndPassPacket(rdram, ctx, runtime, pkt, viewData, itemPtr, extra2, flagT0, hasSkin, (s3 > 0u) ? 1u : 0u, entrySp, entryRa);`
  - After: `pkt = drawBuildMaterialAndPassPacket(rdram, ctx, runtime, pkt, viewData, itemPtr, flagT0, extra2, // NATIVE-DRAW1D ($t0 = vec4*, $a3 = flag)`
  - Proof: In `sub_003BB8E8_decomp` (lines 8726-8735), `$a3` (`$s6 = READ32(drawObj + 0x2Cu)`, i.e. `extra2`) and `$t0` (`$fp = READ32(drawObj + 0x24u)`, i.e. `flagT0`) are passed to `sub_003BBF80`. `sub_003BBF80_decomp` (lines 8273, 8282) uses `$t0` as `fallbackVecPtr` and `$a3` as `flagA3`, matching `drawBuildMaterialAndPassPacket`'s parameter order `(..., itemPtr, fallbackVecPtr, flagA3, flagT1, flagT2, ...)`.

## Argument Order Comparison Table (`drawBuildDrawObjVu1Packet` vs `sub_003BB8E8_decomp`)

| Call | Original (`sub_003BB8E8_decomp`) | New (`drawBuildDrawObjVu1Packet`) | Same |
| --- | --- | --- | --- |
| `drawPktGetWritePtr` (`0x3B3D80`) | `$a0=renderCtx` | `renderCtx` | Yes |
| `drawBuildCameraViewPacket` (`0x3BBDC8`) | `$a0=pkt, $a1=$s7 (extra), $a2=$s6 (extra2)` | `pkt, extra, extra2` | Yes |
| `drawEmitDmaVifHeader` #1 (`0x3AFD98`) | `$a0=pkt, $a1=6, $a2=0x30, $a3=slotVal, $t0=0x01000101, $t1=0x6C068001` | `pkt, 6u, 0x30u, slotVal, 0x01000101u, 0x6C068001u` | Yes |
| `drawEmitDmaVifHeader` #2 (`0x3AFD98`) | `$a0=pkt, $a1=0, $a2=0x10, $a3=0, $t0=0x64018000, $t1=0x11` | `pkt, 0u, 0x10u, 0u, 0x64018000u, 0x11u` | Yes |
| `drawEmitDmaVifHeader` #3 (`0x3AFD98`) | `$a0=pkt, $a1=1, $a2=0x30, $a3=0x007214A0, $t0=6, $t1=0x60028007` | `pkt, 1u, 0x30u, 0x007214A0u, 6u, 0x60028007u` | Yes |
| `drawBuildMaterialAndPassPacket` (`0x3BBF80`) | `$a0=pkt, $a1=viewData, $a2=itemPtr, $a3=$s6 (extra2), $t0=$fp (flagT0), $t1=$s4 (hasSkin), $t2=(s3>0)` | Before: `..., itemPtr, extra2, flagT0, ...`; Fixed: `..., itemPtr, flagT0, extra2, ...` | No -> Fixed (swapped `extra2`/`flagT0`) |
| `drawBuildLightingPacket` (`0x3BC278`) | `$a0=pkt, $a1=$s5 (itemMat), $a2=$s7 (extra), $a3=$fp (flagT0)` | `pkt, itemMat, extra, flagT0` | Yes |
| `drawBuildLightListPacket` (`0x3BC770`) | `$a0=pkt, $a1=$s1 (itemPtr), $a2=$s7 (extra), $a3=sp (&skinFlag)` | `pkt, itemPtr, extra, skinFlag` | Yes |
| `drawBuildObjectHeaderPacket` (`0x3BCC50`) | `$a0=pkt, $a1=$s1 (itemPtr), $a2=$s6 (extra2), $a3=boneMtx, $t0=$s4 (hasSkin), $t1=skinFlag, $f12=0.0f` | `pkt, itemPtr, extra2, boneMtx, hasSkin, skinFlag` | Yes |
| `drawPktSetWritePtr` (`0x3B3D88`) | `$a0=renderCtx, $a1=pkt` | `renderCtx, pkt` | Yes |

Note on `drawSetup_native` (`0x003BBB50`): `sub_003BBB50_decomp` is not present in `ee_gfx_decomp.cpp`. Within `drawSetup_native`, the call to `drawBuildDrawObjVu1Packet(..., entry, renderCtx, cacheFlags, ...)` matches `sub_003BB8E8_decomp`'s entry registers (`$a0=drawObj`, `$a1=viewData`, `$a2=boneMtx`). No other argument swaps were found.

STATUS: DONE
