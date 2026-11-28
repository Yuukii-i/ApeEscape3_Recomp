# CULL5: record what each enemy draw calls. Tiny task. Do NOT build/run/commit. No header edits.
File: PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp. Same env PS2X_CULL2, mark `// PROBE-CULL2`.
While sub_003B45E8_decomp is processing a "current" enemy instance, collect the ordered histogram of guest call
targets made through PS2_DCALL (if PS2_DCALL is a macro in this file, count in one place there; if it lives in a
header, wrap it with a local macro redefinition in this .cpp only; do not edit the header).
Close the collection when sub_003B45E8_decomp really returns (or at the next initial entry of it).
Also record the drawing-buffer free space (the value sub_003B3C60 computes: u32[obj+0x18]-u32[obj+0x14], masked
0x0FFFFFFF, obj = u32[0x64942C]) at open and at close.
Print at close, at most once per second per instance:
`[cull5] calls inst=%08x used=%d  <addr>:<n> <addr>:<n> ...` (used = free at open - free at close; addresses hex,
in first-seen order, one line, up to 40 entries). Calls made without PS2_DCALL (direct C++ calls to *_decomp
functions) are not visible: if sub_003B4A60 or its callees call others that way, add those to the same histogram.
Reply in 2 lines.
