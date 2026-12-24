# Task CS3: make the character select behave like the game's options screen. Implement now.
Follow-up of docs/tasks/CS2.md (rules, helpers and memory layouts stay valid; CS1/CS2 changes are uncommitted in the tree). Edit ONLY PS2Recomp/ps2xRuntime/src/lib/dev/char_select.cpp. No headers, no build, no run, no git changes, no instruction words or disassembly in comments, no AI attribution.
Background: the pause menu is a task object at 0x6925C8 (word 0 = current state function; setter 0x38BE60(a0=0x6925C8, a1=function)). Ring = 0x2A0654; "leave the ring" = 0x2A0274 (folds the ring away with strength 1 -> 0, then its switch does nothing for guest index 0, so it simply stays there calling the help bar hook, then the ring draw function, each frame); "return to the ring" = 0x29FFB0 (unfolds it, then goes to 0x2A0654 itself). "setState(fn)" below = callGuest of 0x38BE60.

## 1. Hand follows the word in the ring (ringInputHook)
While s_onChar, instead of the fixed front place, copy the CURRENT x,y (+0x10,+0x14) of the cs_ring sprite into obj[0]'s sprite for the original call (restore afterwards as now). That gives the same small bob as the other options.

## 2. Picker states: None, Leaving, Grid, Voice, Back, Out
- Ring hook, accept on "Choose character": play OK, setState(0x2A0274), s_picker = Leaving, clear `pressed`, v0 = 5. The ring input hook no longer handles picker input at all (when s_picker != None just run the original path guard: return v0 = 5, ctx->pc = ra, `pressed` = 0; it should not normally be called then).
- All picker work now happens in ringDrawHook, after the ring part, when s_picker != None (function updatePicker). Order each frame:
  a) stat panel: call 0x537360(a0 = word at 0x6925E8, a1 = 0) if that word is not 0, so it slides out;
  b) Leaving: when the float at 0x73FEB4 >= 1 -> Grid (cursor on the character in use, set at opening);
  c) advance the page counters: gridFrame, voiceFrame (float 0..10) move by step = float at guest 0x6F629C (use 0.5 if it is not in 0.05..2) toward 10 when shown, toward 0 otherwise. Grid shown in Grid and Voice; voice shown in Voice. Per cell bounce counters (4 grid, 2 voice) move the same way: toward 10 for the cursor cell when its page counter is 10, else toward 0;
  d) input, only in Grid with gridFrame == 10 and voiceFrame == 0, or in Voice with voiceFrame == 10. accept = pressed & 0x280; cancel = pressed & 0x140; start = pressed & 0x2. Directions as before. After reading set `pressed` to 0;
  e) hand cursor (only when that page's counter is 10);
  f) draw grid and voice (section 3);
  g) Back and gridFrame == 0: setState(0x29FFB0), s_picker = None (s_onChar stays true). Out and gridFrame == 0 and voiceFrame == 0: finishOut().
- Grid: cancel -> cancel sound, Back. accept on Spike -> OK sound, Voice. accept elsewhere -> choose. Voice: cancel -> cancel sound, Grid. accept -> choose. start in either -> OK sound, close sound, Out.
- choose: OK sound, close sound, ps2xRequestWho if it differs from the current one, Out.
- finishOut = what the options screen does when it closes to the game: setState(0x2A0F80); word 0x6925C0 = 0; call 0x2ABCA0(a0 = word at 0x6A3318, f12 = 1.0, f13 = 0.08); call 0x2B8354(a0 = word at 0x6A331C, f12 = 1.0, f13 = 0.08); r = call 0x281870(); r2 = call 0x281994(a0 = r); call 0x27F7FC(a0 = r2, a1 = 0). Skip a call whose pointer argument is 0. Then s_picker = None, s_onChar = false, counters 0. Do the setState first and let the enclosing game function return normally.
- Sounds (keys for 0x362178): cursor move 0x6F5170, OK 0x6F4EF0, cancel 0x6F5050, close 0x6F3290.
- Remove s_ringFade, s_hideRing, the Ease code and the stat panel hook (0x537360 is no longer hooked). v = 0 only when strength <= 0.
- New hook 0x536990 (a0 gauge, a1 show): if a0 == word at 0x6925DC and s_picker is Grid or Voice and the groups are ready, set a1 = 1; then the original. (Keeps the game's OK/Cancel bar up while choosing; it goes down in Leaving, Back and Out by itself.)
- The 500 ms gap reset and the destructor reset clear everything (picker None, onChar false, counters 0).

## 3. Drawing the pages
The layouts now carry key tracks (11 frames of {float time, x, y}): part "win00": +0x98 = window slide; the content slide is at +0x98 of part "title" (cs_grid) / "voice" (cs_voice); the bounce scale is at +0xA4 of part "face0" (cs_grid) / "word0" (cs_voice). At creation remember these part indices; if one is missing or its key pointer is bad, use offset 0 / scale 1.
n = (int)counter clamped 0..10. For win* and back parts y = rect top + window slide[n].y; for every other part y = rect top + content slide[n].y (x likewise + .x). No fading: alpha = colour alpha * 128. Parts of a page are shown while its counter > 0.
Parts face<c>, name<c>, word<c>: sprite scale x,y (+0x38,+0x3C) = bounce scale[n of that cell's bounce counter]. (Extend the part classification: these have the digit at character 4.) Everything else keeps its scale. Colours stay as in CS2.

## Report
Re-read your whole diff once against this spec. Reply in <= 20 lines: what you could not verify, where the spec did not match the code. State plainly that nothing was built.
