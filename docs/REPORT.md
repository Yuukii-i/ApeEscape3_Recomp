Task T120b

Updated the `FIX-T120` shop backdrop strip block in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (marked `// FIX-T120b`):
- Changed condition to `s_shopWide && scaleToShader < 0.999f && uiTag == 26u && ((b.prim >> 4) & 1ull) != 0ull && minX <= 1.0f && maxX >= fbW - 1.0f`, removing the `bw` and `cx - c` tests.
- Removed the vertex x-remapping loop so unscaled full-frame x coordinates stretch across the full window.
- Kept the scissor widening (`0..fbW-1`) and `continue`.
- Left the lower `FIX-T120` scissor block unchanged.

STATUS: DONE
