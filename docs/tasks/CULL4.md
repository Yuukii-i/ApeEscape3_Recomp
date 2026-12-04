# CULL4: probe the per-part box test. Tiny task. Do NOT build/run/commit. No header edits.
File: PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp. Same env PS2X_CULL2, mark `// PROBE-CULL2`.
Use the existing "current" enemy instance (set in sub_003B45E8_decomp). At most once per second per instance+line kind.
1. sub_003BA908_decomp, when "current" is set and entry GPR[31] == 0x3B4AC8. At entry capture:
   a1 = GPR[5], a2 = GPR[6], a3 = GPR[7], t0 = GPR[8]; count = u16[a2+0xE]; boxBase = u32[a2+4]; idxPtr = u32[a1];
   bone0 = u16[idxPtr]. At exit (every return that is the real function end, not a checkpoint resume) print:
   `[cull4] box inst=%08x res=%u count=%u bone0=%u boneT=(%.1f,%.1f,%.1f) mtxT=(%.1f,%.1f,%.1f) boxC=(%.2f,%.2f,%.2f) boxes=%08x bones=%08x mtx=%08x`
   boneT = 3 floats at t0 + bone0*64 + 0x30; mtxT = 3 floats at a3+0x30; boxC = 3 floats at boxBase+0x30.
2. sub_003BA898_decomp (or its caller path inside 3BA908): when "current" is set and GPR[31] is the address 3BA908 uses
   for that call (read the code to find it), print the box handed to it:
   `[cull4] aabb inst=%08x a=(%.2f,%.2f,%.2f) b=(%.2f,%.2f,%.2f) res=%u`  a = 3 floats at GPR[5] (entry), b = 3 floats at GPR[5]+0x10.
3. sub_003B4A60_decomp initial entry with "current" set: `[cull4] part inst=%08x mode=%d group=%08x` mode=(int)GPR[6], group=GPR[5].
Reply in 2 lines.
