# SEL3: Spike's and Jimmy's lines when picked

Implement this now. Tag `// FEAT-SEL3`. File: `PS2Recomp/ps2xRuntime/src/lib/dev/select_room.cpp` only. DO NOT build, run the game
or commit. Do not open C:\reference. Facts were read from the game's code [INFERRED].

## Ground truth
- The room's sound bank `sound/se/boy_girl_select.hd/.bd` can be replaced by one with five sets: 0 Kei, 1 Yumi (unchanged),
  2 Spike (voice set `spike_ps1`), 3 Spike (`spike_ae2`), 4 Jimmy. Every set has request 1 (said first) and 0 (said second).
- Picked state 0x204604 plays Kei's lines when its counter (0x73B25C) is 0x14 (request 1) and 0x60 (request 0); state 0x204BB4
  plays Yumi's when 0x73B26C is 0x14 and 0x7E. Both go 0x362178 -> 0x362368 -> 0x35B0A8 -> `jal 0x5B514C` at 0x35B164
  (return address 0x35B16C) with a0 = out, a1 = bank, a2 = set number, a3 = request number, t0 = parameters.
- Today `pickHook` steps the counter over those values for Spike and Jimmy, so they are silent.

## Do
1. When both `sound/se/boy_girl_select.hd` and `.bd` were replaced (`ps2xReplacementInstalled` with the file paths), do not step
   the counter for Spike or Jimmy. In that same call of `pickHook`, when the counter is at a line value, set a static "his set"
   (Spike: 3 when `ps2xGetVoiceSet()` is `spike_ae2`, else 2; Jimmy: 4) before the original runs, clear it after.
   When the bank is not replaced: step over the counter values as today.
2. Hook 0x5B514C. Only when "his set" is pending, `ctx->pc` is the entry, ra is 0x35B16C and a2 is 0 (Spike) or 1 (Jimmy):
   put his set number in a2, clear the pending value, log `[room] line set=%u request=%u`. Then always run the original as a
   plain tail call (`s_orig(rdram, ctx, runtime)`), never through runGuest. It is called for every sound in the game: with
   nothing pending the hook must cost one compare.
3. If the hook cannot be installed, behave as if the bank were not replaced.
4. The two calls are on the guest thread; no locks. Nothing else changes.

## Reply (8 lines at most)
Line ranges, deviations, risks. Say whether the call at 0x35B164 really goes through the function table (so the hook is seen).
