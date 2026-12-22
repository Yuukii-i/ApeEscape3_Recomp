# Task DRAW1e: fix dropped blend types in NATIVE-DRAW1, add capture filters (implement this now)

FIRST RULE: use only your file tools (read, search, edit). Do NOT run any terminal command, build, script or the game;
a single attempt ends the whole run.

## Files (no headers, nothing else)
A = PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp (NATIVE-DRAW1 only)
B = PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp (`cap` command only)
C = ps2_debug_panel.cpp under PS2Recomp/ps2xRuntime/src (panel start state only)

## Ground truth (2026-12-20)
- User saw wrong fog in the level briefing with draw on. Log: bd238_jt fallback about 8 per frame in hub/briefing, 0 in levels,
  so the 52 identical captures never covered it.
- Jump table at 0x721618 (36 entries, read from RAM): type 1 -> 3BD26C; 2 -> 3BD288; 16 -> 3BD290; 17 -> 3BD298;
  18 -> 3BD2A0; 32 -> 3BD2A8; 33 -> 3BD2B0; 34 -> 3BD2B8; all others -> 3BD270. (3BD280 = nothing written, type 0.)
- All of them write one quadword at cur and return cur+16: low = value, high = 0x42. Values: 3BD26C 0x40, 3BD270 0 (t4 = 0 from
  3BD238), 3BD288 0, 3BD290 0x44, 3BD298 0x48, 3BD2A0 0x42, 3BD2A8 0x54, 3BD2B0 0x58, 3BD2B8 0x52.
- Cause: 3BD2A8/3BD2B0/3BD2B8 only set $t4, set ctx->pc = 0x3BD270 and RETURN. The caller must continue at the new pc
  (PS2_DCALL does that through ps2DcallContinue, include ps2_dcall.h). The DRAW1 fallback calls `fn` once, so the quadword is never
  written and cur does not advance.

## Do
1. A, drawBuildMaterialAndPassPacket: add the missing targets 3BD26C, 3BD270, 3BD2A8, 3BD2B0, 3BD2B8 to the switch with the values
   above (keep the table read and the `default` fallback). // NATIVE-DRAW1E
2. A, both fallbacks (3BD238 default case, 3BCC50 in drawBuildObjectHeaderPacket): replace the single `fn(...)` call by
   PS2_DCALL(target, ra) with $ra set to the original return address (0x3BC000-range address used by sub_003BBF80_decomp for
   3BD238, i.e. 0x3BBFFC; 0x3BBAF0 for 3BCC50), so chained jumps are followed. Keep g_ps2xSuppressCheckpoint handling and restore
   $sp and $ra afterwards as now. If PS2_DCALL returns false, log once with the target and ctx->pc.
3. B: `cap <pc> <skip> <count> [blend|uv]`. With a filter, only calls that match count for skip/count, and the 37-call stride is 1.
   Matching is for pc 0x003BBB50 only: matDesc = $a1; sub = [matDesc+8]; n = [sub+4] & 0xFFFFFF; items = [sub+8], stride 16;
   item mat = [item+0]. `blend`: any item with [mat+0x24] in {1,32,33,34} or (3..15, 19..31, 35). `uv`: any item with
   [[item+8]+0x10] != 0 or [[item+8]] != 0. Bounds-check every address against PS2_RAM_SIZE (mask 0x1FFFFFFF); limit n to 256.
   Print the filter in the "armed" line and the matching types in the capture line.
4. C: env PS2X_PANEL_HIDE=1 makes the settings panel start hidden (apply once, in the .cpp). F1 still opens it. Default unchanged.

## Acceptance
Compiles (Claude builds). Claude captures blend and uv calls in the hub and while a level loads: all must be identical.

Budget: prefix each step "[call N/30]", stop at 30. DO NOT build, DO NOT run the game, DO NOT commit.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task DRAW1e`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier.
Then end your chat reply with exactly `=== TASK DRAW1e FINISHED ===` (or `=== TASK DRAW1e BLOCKED ===`) on its own line.