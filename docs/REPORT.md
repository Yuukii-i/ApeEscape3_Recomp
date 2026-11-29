Task SE19

## Changes (`// FIX-SUN5`)
1. **Part A — Prevent HUD sprites from being flagged as sun items (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)**:
   - In the `g_rdAspectK > 1.0f` 2D layout loop (`rd_view.cpp:4201-4246`), flare sprites are now flagged (`isSunItem = true`) only when `b.test == 0x33001ull` (alongside `layoutSunStep2 && sunTextured && sunAbe && (b.alpha & 0xFFull) == 0x58ull && ((b.alpha >> 32) & 0xFFull) == 128ull`).
   - Added closing-sprite reset inside the `!sunTextured` branch (`rd_view.cpp:4235-4240`): when `layoutSunStep2 && sunAbe && (b.alpha & 0xFFull) == 0x01ull && b.test == 0x31001ull` and full-screen (`minX <= 1.0f && maxX >= fbW - 1.0f && bh >= 0.9f * fbH`), resets `layoutSunStep1 = false; layoutSunStep2 = false;`. State is also reset per frame (`layoutSunStep1 = false, layoutSunStep2 = false` at loop start).
   - HUD sprites after the sun sequence (e.g. `TEST 0x50002`) now retain their normal HUD anchoring.
2. **Part B — Full-width scissor for sun/flare items (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)**:
   - For `isSunItem && b.scissor != 0ull` in both the `s_uiLayout && uiTag != 0u` branch (`rd_view.cpp:4328-4332`) and the fallback centre-scaling branch (`rd_view.cpp:4381-4385`), `b.scissor` now keeps `y` unchanged and sets `x` to `0 .. fbW - 1` (same as `FIX-SNOW1`), while vertex `x` positions keep centre scaling (`scaleToShader`).
3. **Cleanup (`PROBE-SUN`)**:
   - Removed `[sunv]` readback (`SunReadbackSlot`, `VK_IMAGE_USAGE_TRANSFER_SRC_BIT` on `visImage`, `createHostBuffer` readback buffers, `vkCmdCopyImageToBuffer` copies, and `[sunv]` log) from `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`.
   - Removed `[sunf]` log from `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`.
   - Kept `PS2X_RD_SUNFLARE=0`, `PS2X_RD_SUNFLARE=force`, and `[sun]` log.

## Verification & Findings
1. **Sample rect & full-screen alpha write outside 4:3 centre**:
   - `applyScissor` (`rd_view.cpp:5069`) treats `x0 <= 0.0f && xe >= fbSize[0]` as full-width (`[vx, vx + vw]`), whereas `FIX-SUN4`'s narrowed scissor (`x0 > 0, xe < fbW`) caused `applyScissor` to divide by `k` again and clip to 4:3. With `0 .. fbW - 1`, `applyScissor` uses the full widened box.
   - `get2dBbox` (`rd_view.cpp:4953-4964`) and `draw2dUntil` step 1/2/5 detection (`rd_view.cpp:5658-5666, 5780-5800`) do not clamp `x` to 4:3.
   - `sunSampleRect` (`rd_enhance_vk.inc:2515-2519`) maps `x0, x1` across `[vpX, vpX + vpW]` (the full widened viewport) and clamps UVs to `[0.0f, 1.0f]` (the render target), and `sunApplyAlpha` (`rd_enhance_vk.inc:2613-2617`) sets viewport and scissor to `{s_vk.vpX, ..., s_vk.vpW, s_vk.vpH}` (the full widened viewport). Nothing in `rd_view.cpp` or `rd_enhance_vk.inc` clamps `x` to 4:3.
2. **Syntax / scope check**: Re-read all edited regions in `rd_view.cpp` and `rd_enhance_vk.inc` (catching and fixing an initially unreachable `else if (!sunTextured)` branch); no undeclared identifiers, lambda capture issues, or use-before-declaration remain.

STATUS: DONE
