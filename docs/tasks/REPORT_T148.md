Task T148

## Changes
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp` (lines 2960-2964, in `rdgfx_vk::init()`):
  - Added static initialization `s_rdZq` reading `std::getenv("PS2X_RD_ZQ")`, returning `1` if it starts with `'1'` and `0` otherwise.
  - Set `s_vk.pc._pad0 = s_rdZq;` immediately after `s_vk.pc = PushConstants{};` and the default field initializations. No subsequent code in `rd_gfx_vk.cpp` resets `s_vk.pc._pad0` to `0` (`prepareDraw` copies `s_vk.pc` into `effectivePc` without modifying `_pad0`, and `setUniform*` only update their respective fields).
- `PS2Recomp/ps2xRuntime/shaders/rd.frag` (lines 83-88, at the end of `main()`):
  - Added PS2-style 24-bit depth rounding guarded by `pc._pad0 == 1 && pc.uMode2d == 0 && abs(pc.uVpZ.x) > 1e-6`, computing `float q = 0.5 / abs(pc.uVpZ.x);` and `gl_FragDepth = clamp(floor(gl_FragCoord.z / q + 0.5) * q, 0.0, 1.0);`.
  - In the `else` branch, assigned `gl_FragDepth = gl_FragCoord.z;` so `gl_FragDepth` is always written on all execution paths as required by GLSL/Vulkan.
  - All other fragment behaviour (`discard`, alpha, fog) is unchanged.
- `PS2Recomp/ps2xRuntime/shaders/rd.vert`: untouched.

## uVpZ Verification for 3D Draws
- In `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (lines 5516-5518), `vpZ` (`{ g_rdGpu.vpScaleZ, g_rdGpu.vpOffsetZ }`) is uploaded via `rdSetUniformVec2(rdgfx::Uniform::VpZ, vpZ)` before the 2D/3D draw loop begins.
- Because `g_rdGpu.vpScaleZ` can be `0.0f` (for instance before a 3D viewport is configured, which is also guarded against at lines 5938-5939 of `rd_view.cpp`), `rd.frag` checks `abs(pc.uVpZ.x) > 1e-6` before dividing by `abs(pc.uVpZ.x)` and falls back to `gl_FragCoord.z` otherwise.

STATUS: DONE
