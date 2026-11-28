# CULL2: log the model-level view test. Tiny task. Do NOT build/run/commit. No header edits.
File: PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp, function sub_003BAAC0_decomp (~line 4989).
Mark every added line `// PROBE-CULL2`. With PS2X_CULL2 unset behaviour is unchanged (read env once).
Only when the guest return address GPR[31] == 0x2685E0 (call from the model LOD routine):
1. Remember per instance (s2 = GPR[18]) and print with the project's ps2xSafeLog, for each distinct s2 at most once
   per second, ONLY for instances whose first LOD entry has range 0..1000:
   lod = u32[s2+0x3C]; lo = f32[lod+0x30]; hi = f32[lod+0x34]; asset = u32[lod+4].
2. Line (print at the function's exit so the result is known; every return path):
   `[cull2] inst=%08x asset=%08x center=(%.1f,%.1f,%.1f) rad=%.2f f22=%.4f res=%u cam=%08x`
   center = 3 floats at guest address a1 (GPR[5] at entry), rad = f[12] at entry, f22 = ctx->f[22],
   res = GPR[2] at exit, cam = GPR[4] at entry.
Also count all calls from that return address and print once per second:
   `[cull2] calls=%u res0=%u res1=%u res2=%u`
Reply in 2 lines.
