# Task SWM1: faster swimming under water while jump is held (PS1 behaviour)

Implement this now. ONE file: PS2Recomp/ps2xRuntime/src/lib/dev/player_registry.cpp. No headers, no other files, no build,
do not run the game, no commit, do not open C:\reference. Follow the style of the GAD2/GAD3 flyer hook in the same file
(lookupFunction / replaceFunction, saveRange checks, runOriginal, RAII restore, first-run log lines).

## Facts (read from the game's code)
- 0x005A26D8 (self a0, f12 = 90.0): the under-water steering, once per frame. actor = u32 at self+0x20. When the stick
  is moved it calls 0x003455A4(actor a0, f12 = 4.2 target speed, f13), and always, near its end, 0x005A3260(self a0,
  a1 = moving 0/1). Each has its own file in recomp_source (sub_<ADDR>_0x<addr>.cpp).
- 0x005A3260 picks the looping swim sound. It does nothing if u32 self+0x44 already equals 1 (moving) or 2 (not moving);
  else it stores that value and starts a sound chosen by the byte self+0x3F: a1 != 0 -> "Mech_Start_Speed_InWater" if the
  byte is non-zero, "Mech_Start_Speed_Water" if it is zero.
- Pad object at 0x006496F8: u32 held at +0, u32 pressed at +4. Bit 0x1000 held keeps the player under water
  (0x003439A0 query 13, query 10 = pressed). I believe it is jump (R1). VERIFY from code (who fills 0x006496F8 and the
  button table it uses; or other users of query 10/13) and report the evidence; use the right bit if it is another one.
- PS1 original: steering strength 21 normally, 32 while jump is held.

## Behaviour
1. On when chosenGadgets() == "ae1"; PS2X_FAST_SWIM=0 turns it off, =1 turns it on with any gadgets. Off = no hook installed.
2. Wrap 0x005A26D8: only marks "inside" (RAII, guest thread; must be cleared however the original is left).
3. Wrap 0x003455A4: if inside, jump held, and f12 is 4.2 (+-0.01): multiply f12 by 32/21 and mark "boosting this frame".
   Every other call passes through untouched and cheaply (it is used by all walking code).
4. Wrap 0x005A3260: if inside and a1 != 0:
   - if boosting differs from the last call's boosting for this self, store 0 to self+0x44 first so the sound changes;
   - if boosting and gadgets are ae1, byte self+0x3F is 0 only during the original call, then put back exactly.
   If a1 == 0 or not inside: forget the last boosting state, call the original untouched.
   IMPORTANT: check in recomp_source how the sound start (0x00349C1C) treats the previous swim sound when the choice
   changes (same slot replaced, or both keep playing). If the old one would keep playing, stop it the way the game does.
5. All three hooks install together or not at all (restore the ones already placed if one fails). One log line for the
   install, one at the first boost.
6. Calls inside recompiled code may be direct C++ calls that skip replaceFunction. Check that the calls
   0x5A26D8 -> 0x3455A4 and 0x5A26D8 -> 0x5A3260 and the callers of 0x5A26D8 (0x5A1D14, 0x5A20A8) go through the function
   table; report the lines. If one does not, say so and use the closest safe alternative.

## Report (as your final message, short)
Diff stat, the button evidence, the sound replacement answer, the call-path check, anything uncertain.
