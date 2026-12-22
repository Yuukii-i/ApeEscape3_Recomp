# Task DRAW1c: two one-line fixes in NATIVE-DRAW1 (implement this now)

FIRST RULE: use only your file tools (read, search, edit). Do NOT run any terminal command, build, script or the game;
a single attempt ends the whole run.

## File (the only one to edit)
PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp. No headers. Change nothing except the two places below.

## Ground truth (52 captured calls, 2026-12-20: 20/20 cache hits identical, 0/32 full setups identical)
1. Wrong VIF word in the material packet, all 32 full setups: original 0x6C098000, new code 0x6C0901CA.
   The original sub_003BBF80_decomp (line 8497) uses `(qwc2M1 << 16) | 0x6C008000u` with no zero check.
   drawBuildMaterialAndPassPacket (line 50270) uses `0x6C0001CAu`.
   (0x1CA is correct in drawBuildObjectHeaderPacket, line 50687: do NOT change that one.)
2. 0x60 bytes too many allocated per key. WRITE32 (ps2_runtime_macros.h:683) evaluates `val` TWICE (trace, then write), so
   line 49902 `WRITE32(p10 + off, drawPktAllocTailQwc(..., 6u));` allocates two blocks and stores the second.

## Do
1. Line 50270: `const uint32_t vif1 = (qwc2M1 << 16) | 0x6C008000u; // NATIVE-DRAW1C (3BBF80)`
2. Line 49902: call drawPktAllocTailQwc once into `const uint32_t block = ...;`, then `WRITE32(p10 + off, block);`
   with a short comment that WRITE32 evaluates its value twice. Keep the order: key copy write, allocation, p10 write, p14 write.
3. Read the DRAW1 code (48985-51477) once for any other READ/WRITE macro whose address or value argument has a side effect
   (allocation, ++, a call that writes memory). Claude's search found only line 49902. Fix any other the same way and list it.

## Acceptance
Diff of only those lines. Claude builds and compares: 52/52 calls must be identical.

Budget: prefix each step "[call N/12]", stop at 12. DO NOT build, DO NOT run the game, DO NOT commit.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task DRAW1c`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier.
Then end your chat reply with exactly `=== TASK DRAW1c FINISHED ===` (or `=== TASK DRAW1c BLOCKED ===`) on its own line.