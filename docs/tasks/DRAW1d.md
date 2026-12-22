# Task DRAW1d: one swapped argument pair in NATIVE-DRAW1 (implement this now)

FIRST RULE: use only your file tools (read, search, edit). Do NOT run any terminal command, build, script or the game;
a single attempt ends the whole run.

## File (the only one to edit)
PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp. No headers. Change only the one call below.

## Ground truth (52 captured calls, 2026-12-20: 44 identical, 8 not)
- 7 calls: the vec4 at material packet +0x30 is wrong (original e.g. 0.53,0.54,0.52,1.0). 1 call: GIF tag word
  0x4036C000 instead of 0x4026C000 (the flagA3 bit).
- Cause: original sub_003BB8E8_decomp (lines 8729-8735) calls sub_003BBF80 with $a3 = $s6 = READ32(drawObj+0x2C) (extra2)
  and $t0 = $fp = READ32(drawObj+0x24) (flagT0). sub_003BBF80_decomp (lines 8273, 8282) uses $t0 as the fallback vec4
  pointer and $a3 as flagA3.
- drawBuildMaterialAndPassPacket's parameters are (..., itemPtr, fallbackVecPtr, flagA3, flagT1, flagT2, ...), but
  drawBuildDrawObjVu1Packet (about line 50755) passes `itemPtr, extra2, flagT0, hasSkin, ...`: the two are swapped.

## Do
1. In that call pass `itemPtr, flagT0, extra2, hasSkin, ...` and add the comment `// NATIVE-DRAW1D ($t0 = vec4*, $a3 = flag)`.
   Leave the function's parameter list as it is.
2. Compare the argument order of the other calls in drawBuildDrawObjVu1Packet and drawSetup_native with the register setup in
   sub_003BB8E8_decomp and sub_003BBB50_decomp ($a0-$a3, $t0-$t2). Report a table (call, original, new, same yes/no). Fix only a
   swap you can prove from the original code, and list it.

## Acceptance
Diff of only that call. Claude builds and compares: 52/52 calls must be identical.

Budget: prefix each step "[call N/15]", stop at 15. DO NOT build, DO NOT run the game, DO NOT commit.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task DRAW1d`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier.
Then end your chat reply with exactly `=== TASK DRAW1d FINISHED ===` (or `=== TASK DRAW1d BLOCKED ===`) on its own line.