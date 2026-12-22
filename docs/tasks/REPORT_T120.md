Task T120

Implemented shop widescreen layout fixes (`// FIX-T120`) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` inside the `if (s_uiLayout && uiTag != 0u) // FIX-UI5` block:

1. Cached `PS2X_SHOP_WIDE` in `s_shopWide` (default on; disabled when `PS2X_SHOP_WIDE=0`).
2. Shop backdrop strips (`uiTag == 26u`, textured via `((b.prim >> 4) & 1ull) != 0ull`, `bw >= 0.85f * fbW && bw < fbW - 2.0f`, centred with `std::fabs(cx - c) <= 0.02f * fbW`): remapped vertex x via `(vx2 - minX) * fbW / bw`, widened `b.scissor` x range to `0..fbW-1` (preserving y bits) when `b.scissor != 0ull`, and continued.
3. Other `uiTag == 26u` batches in the `anchor == 0 && b.scissor != 0ull` block: read the scissor x range from `b.scissor` as `sx0 = static_cast<float>(b.scissor & 0x7FFull)` and `sx1 = static_cast<float>((b.scissor >> 16) & 0x7FFull)`. When `(sx1 - sx0) >= 0.85f * fbW`, set `n0 = 0.0f` and `n1 = fbW - 1.0f` (preserving y bits when repacking `b.scissor`), while keeping vertex mapping and narrower scissors unchanged.
4. Confirmed 4:3 and other tags are untouched: both `FIX-T120` branches are gated on `scaleToShader < 0.999f` (at 4:3 `scaleToShader` is `1.0f`) and `uiTag == 26u`, leaving all other tags, tag 17 level-select code, and anchor logic unchanged. No headers were modified and no shell commands were run.

STATUS: DONE
