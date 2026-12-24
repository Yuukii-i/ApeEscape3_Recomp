# Task CS1: "Choose character" in the pause ring, quick grid, voice window. Implement now.
All paths under PS2Recomp/ps2xRuntime/. Edit .cpp files and the source list in CMakeLists.txt ONLY. NO header edits, no new headers (use extern declarations, as dev_console.cpp does). Do NOT build, run the game, or commit. No raw instruction words or disassembly in comments. Mark with // FEAT-CS1 sparingly.

## Files
- NEW src/lib/dev/char_select.cpp (add to CMakeLists.txt right after src/lib/dev/free_cam.cpp).
- src/lib/dev/dev_console.cpp: export helpers, gate the reload, call the installer.
- src/lib/platform/ps2_sdl_platform.cpp: one accessor `bool ps2xSdlGetPresentRect(float out[4], float swap[2])` from g_sdl.presentDstX/Y/W/H and presentSwapW/H (false when any size is 0; stub returning false beside the other stubs near line 3369).
- the file with PS2DebugPanel::draw (ps2_debug_panel.cpp): draw the overlay even when the panel is hidden.

## dev_console.cpp
- `bool ps2xRequestWho(const char *name)` = the body of the `who` command for a roster name (the command now calls it; "next" still works). `const char *ps2xCurrentWho(const uint8_t *rdram)`: main character word 0x649910 == 1 -> "yumi"; else by ps2xGetVoiceSet(): spike_ps1 -> "spike", spike_ae2 -> "spike_ae2", jimmy -> "jimmy", otherwise "kei".
- In devConsoleAreaUpdateWrapper start a pending reload only when the word at 0x6925C0 (pause menu active) is 0; otherwise leave it pending and continue normally.
- In ps2xDevConsoleInstall call `ps2xCharSelectInstall(rt)`.

## char_select.cpp, guest side (runs on the guest thread)
Install: only if env PS2X_CHARSELECT is not "0" AND mods/ui_select/atlas.bin loads; lookupFunction + replaceFunction for 0x537FDC (ring draw) and 0x5381D4 (ring input). Call originals through a loop like kbmRunGuestToReturn in free_cam.cpp (start with the original function pointer, NOT ps2Dcall of the hooked address, then continue while ctx->pc != entry ra, same guards). If the entry pc is not the function address, or it does not reach ra, pass through and do no post-processing. Bounds-check every guest pointer (mask 0x1FFFFFFF, inside PS2_RAM_SIZE) before use; on a bad pointer do nothing extra.
Ring object `self` = a0 at entry: +0..+0x10 five group pointers, +0x18 frames left (int), +0x1C active (u8), +0x1D reverse (u8), +0x20 index 0..4. Group: +4 -> tracks array, +8 -> slots array. track = tracks[0]: rect floats left,top,right,bottom at +0x60; +0x84 float opacity; +0x98 -> position keys (60 * {float time,x,y}); +0xA4 -> scale keys (60 * {float time,sx,sy}). slot = slots base: +0 -> sprite, +7 alpha byte, +0x14 "changed" byte. Sprite: x,y floats at +0x10,+0x14; scale x,y at +0x38,+0x3C; four RGBA colour words at +0x74 (alpha = top byte).
State: s_onChar (bool), s_picker {None,Grid,Voice}, s_hideRing. The guest index stays 0 while "Choose character" is in front; logical index L = s_onChar ? 5 : index.

### Ring draw hook (f12 = alpha strength, f13 = position scale; read them BEFORE the call)
If more than 500 ms (steady_clock) passed since the last ring draw: s_onChar=false, picker=None, s_hideRing=false. Read left/active/reverse BEFORE the original call. Call original. Then for k = 0..5:
 STOP = {0,12,24,30,36,48}; j=(k-L+6)%6; a=STOP[j]; if active and left>0: jPrev=(j + (reverse?-1:1) + 6)%6, d = shortest signed difference STOP[jPrev]-a over 60 (range -30..30), f=a+d*left/12, wrapped to 0..60; else f=a.
 pos frame n=(int)(f*f13), clamp 0..59; g=min(f,60-f) as int; v=(30-g)*f12*(g<6?0.026666665:0.013333333)+0.2; when f12<=0 or s_hideRing or picker!=None: v=0. If f12<1 multiply v's constant 0.2 as the game does (leave it as is), except hidden = 0.
 k<5: write sprite x = left+keyx, y = top+keyy, scale from the scale key, alpha byte = (u8)(v * track[+0x84] * float at guest 0x71E184) to slot+7 and to the top byte of the four colour words, slot+0x14 = 1.
 k==5: publish to the overlay snapshot: centre = rect centre + key, scale = sy key, alpha = v.
### Ring input hook
 `pressed` = word at 0x6496FC. Direction object at 0x699D38: +0 int dir, +4 u8 new press, +0xC int hold count; dir fires when new, or count>20 and (count&3)==0. dir: 1 up, 2 down, 3 left, 4 right. Accept = pressed & 0x280. Cancel = pressed & 2.
 A) picker open: do NOT call the original. Handle input (below), then clear `pressed` to 0, set v0 = 5, ctx->pc = ra. For close-after-choice set `pressed` = 0x80 and v0 = 0 instead (the game then plays its own "Return to game" close), with s_picker=None, s_hideRing=true.
 B) picker closed: if s_onChar, temporarily place obj[0]'s sprite x,y at the front place (rect left/top + position key 0) so the hand cursor points there, and restore after the call. Save active before; call original; if active went 0->1: reverse==0: L 5 -> index 0, onChar=false; L 4 -> (guest index is now 0) onChar=true; reverse!=0: L 5 -> index 4, onChar=false; L 0 -> force guest index 0, onChar=true. Return value: 9 stays 9; else onChar ? 5 : index. Then if onChar, v0 != 9, not active, Accept and not Cancel: open Grid (cursor on the character in use), play accept sound, clear `pressed`.
 Grid: 2x2 {kei,yumi,spike,jimmy}; left/right/up/down without wrap; accept on Spike opens Voice (cursor on the voice in use if he is in use, else PS1); accept elsewhere = choose; cancel = Grid closes back to the ring. Voice: up/down {PS1 = "spike", Ape Escape 2 = "spike_ae2"}; accept = choose; cancel = back to Grid.
 choose: if it differs from ps2xCurrentWho call ps2xRequestWho; then close as in A.
 Sounds: guest function 0x362178, a0 = key address: move 0x6F3CB0, accept 0x6F36F0, cancel 0x6F3650 (choose: none, the game plays its own). Call with a saved and restored R5900Context and g_currentExecutingFunction, a scratch stack 0x200 below sp aligned 16, ra = the hook's own ra, same run-to-return loop.
 Log one ps2xSafeLog line per event ([charsel] open / choose <name> / close / install ok or why not).

## Overlay side (UI thread)
Snapshot struct under a mutex with a steady_clock stamp. `bool ps2xCharSelectOverlayActive()`: snapshot younger than 250 ms and (word alpha > 0.001 or picker open). `void ps2xCharSelectDraw()`: ImGui::GetBackgroundDrawList(), one atlas texture.
atlas.bin: 'UIA1', u32 w,h,count; count*(char name[32], u32 x,y,w,h); then w*h RGBA8 (validate sizes against file size). Texture: ImTextureData (ImGui 1.92.7): Create(ImTextureFormat_RGBA32,w,h), copy pixels, ImGui::RegisterUserTexture (imgui_internal.h) once on the UI thread, draw with tex->GetTexRef(). Check in build/_deps/imgui-src (imgui.h, imgui_draw.cpp, backends/imgui_impl_vulkan.cpp) that a user texture is uploaded and not freed or asserted on; also read how the shutdown path treats it and unregister/destroy there if needed.
PS2DebugPanel::draw: include ps2xCharSelectOverlayActive() (SDL path only) in the early-return condition and call the draw before EndFrame. It must work with the panel hidden and without PS2X_DEV_UI; check that ImGui is initialised in that case and that toggling F1 still works.
4:3 box: from ps2xSdlGetPresentRect, scaled by io.DisplaySize / swap size; if dstW/dstH >= 4/3: height = dstH, width = dstH*4/3, centred; else width = dstW, height = width*3/4, centred. All numbers below are fractions: x,w of box width W; y,h of box height H. "fit" = keep aspect, centred.
- Ring word "character": centre (cx,cy), size (atlas w/4/256*0.5*scale*W, atlas h/4/32*0.0714*scale*H), alpha.
- Picker open: black alpha 0.62 over the whole present rect. Title "character": x0 y.05 w1 h.084 fit. Panel (nine-slice "panel", 60 source px corners -> .03H): x.09 y.17 w.82 h.58. Cells: x = .124 or .512, y = .22 or .475, w.364 h.225; fill 1b1c66 at 80%, cursor cell 3b46c0 at 90%; radius .016H; border .005H: cursor ffd714; in use 35e05a; both = yellow with green just inside. Face: box .115W x .17H, left = cell left + .02W + .005H, vertically centred, fit. Name: after the face + .02W, height .07H, max width .19W, vertically centred, left aligned.
- Voice window: another black .5 over the 4:3 box, then solid 1c1d74 (radius .02H) + panel at x.25 y.25 w.5 h.46; "voice" height .054 centred at y.295 (top); rows x.28 w.44 h.132 at y.375 and y.533, same cell colours; words voice_ps1 / voice_ae2 height .056, max width 88% of the row, centred.
- Hand: height .07H, left = target cell left - .05W + a 0..0.008W back-and-forth over 1 s, vertically centred on the cell; drawn last.
- Bars at y.87 h.066 w.22: OK x.45, Cancel x.69: "navi" stretched to 100% x 82% height, then button (85% of h) at +.01W, then label (64% of h) after 4% of the bar width.

## Report
Re-read your whole diff once against this spec. Reply in <= 25 lines: files touched, anything you could not verify, any place where the spec did not match the code. State plainly that nothing was built.
