# CULL3: extend the CULL2 probe to the later exits. Tiny task. Do NOT build/run/commit. No header edits.
File: PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp. Same env PS2X_CULL2, mark `// PROBE-CULL2`.
Only instances whose asset is 0x01A4BA20 (asset = u32[u32[s2+0x3C]+4], s2 = GPR[18]). Print with ps2xSafeLog,
each line kind at most once per second per instance:
1. sub_003B3C60_decomp, only when GPR[31] == 0x26871C, at exit:
   `[cull3] free inst=%08x lod=%d free=%u`   lod = (int)GPR[21] at entry, free = GPR[2] at exit.
2. sub_003B45E8_decomp, only at its initial entry (not a resume case) when GPR[31] == 0x268798:
   `[cull3] draw inst=%08x model=%08x a2=%08x`  model = GPR[5], a2 = GPR[6]; remember inst as "current".
   Any other initial entry of sub_003B45E8_decomp clears "current".
3. sub_003B4818_decomp, initial entry only: if "current" is set, count it; and when "current" is set also record
   a1 = GPR[5] and a2 = GPR[6]. Print with the draw line of the NEXT second for that instance:
   `[cull3] parts inst=%08x count=%u lastA1=%08x lastA2=%u`.
Reply in 2 lines.
