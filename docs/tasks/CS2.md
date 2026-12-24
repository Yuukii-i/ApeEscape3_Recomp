# Task CS2: draw the character select with the game's own menu system. Implement now.
Follow-up of docs/tasks/CS1.md (its rules, addresses, ring maths, input logic, sounds and guest-call helpers stay valid). All paths under PS2Recomp/ps2xRuntime/. .cpp files only, NO header edits. Do NOT build, run the game, commit or touch git state (except as said in 1). No instruction words or disassembly in comments. No AI attribution.
Why: the overlay layer is not in step with the game's frames. The pieces now live in an extended copy of the game's own menu file (built by a script from the player's disc), so the game itself loads and draws them.

## 1. Remove the overlay
Delete from char_select.cpp: atlas loading, ImGui code, snapshot, mutex, ps2xCharSelectOverlayActive/Draw. Undo the CS1 edits in src/lib/ps2_debug_panel.cpp and src/lib/platform/ps2_sdl_platform.cpp so `git diff` shows neither file.

## 2. src/lib/Kernel/Stubs/IsoDisc.cpp: serve the extended menu file
On a successful open() (unless env PS2X_CHARSELECT is "0") read mods/ui_select/ui.txt: skip '#' lines; one line `indexByteOffset oldSector oldSize newSector newSize firstLba fileName` (decimal; file name without path separators). Load mods/ui_select/<fileName>, length must equal newSize; the 8 disc bytes at indexByteOffset must equal oldSector,oldSize (LE u32); firstLba must be >= m_totalSectors. Otherwise log `[uipack] off: <why>` to stderr and leave it off; if fine log `[uipack] active`.
In readSectors: a read with lsn >= firstLba and inside the file's sectors (rounded up) is served from memory, zero-filled past the end, without touching the disc file; a normal read overlapping the 8 index bytes gets newSector,newSize written into the buffer after the read (same clipping as applyVoiceOverlay). Everything else unchanged. Export `bool ps2xUiPackActive()` (atomic). Keep the locking consistent (open() holds m_mutex; do not lock it twice).

## 3. char_select.cpp hooks (all with replaceFunction; pass through when entry pc is not the function address)
Install the hooks when PS2X_CHARSELECT is not "0"; every hook checks ps2xUiPackActive() at run time and behaves exactly like the original when it is false or the groups do not exist.
- 0x288498 (a0 layer, a1 texture places): when a0==6 and a1 < 0x30 set a1 = 0x30, then original.
- 0x537E90 (ring constructor): original, then create three groups: "cs_ring", "cs_grid", "cs_voice". Forget older pointers without freeing. createGroup(name): obj = call 0x41B800(0x1C); zero 0x1C bytes; layout = call 0x38FCC4(word at 0x6A3320, name, 0x6F3938, 0x6F3940) (name string placed in the scratch stack area, above the callee's sp); if layout is 0: free obj with 0x41A3B0, log, drop all; call 0x38D2DC(obj, layout); 0x38D610(obj, 6); 0x38DA5C(obj, 0xC). The hook's own return registers must be those of the original (save/restore ctx round the extra calls).
- 0x537F78 (ring destructor): for each group: call 0x38D4FC(obj), 0x41A3B0(obj), clear; then original.
- 0x537360 (stat panel; a1 = show): when the picker is open or closing after a choice, a1 = 0; then original.
- 0x537FDC and 0x5381D4 as in CS1, with the changes below.
Group in guest memory: +0 layout (byte +4 = part count, part i at layout+0x10+0xB8*i: name[32], rect 4 floats at +0x60, +0x84 opacity), +8 slots (0x18 each: +0 sprite, +4..+7 r,g,b,a bytes, +0x14 changed). Sprite: +4 flags (bit 8 = draw this frame, set it every frame a part is shown, never clear anything), x,y +0x10/+0x14, scale +0x38/+0x3C, four colour words +0x74.
Classify parts by name at creation and store sprite addresses in host arrays (refresh each frame from the slots with bounds checks).

### Ring draw
k = 0..5 all go through ONE code path (group 5 = cs_ring; for it also set flag 8 and r,g,b = 0x7F). v is additionally multiplied by s_ringFade. Remove the snapshot.
s_ringFade: once per ring draw call moves by 0.08 toward 0 while the picker is open, toward 1 otherwise; clamp; reset to 1 on the 500 ms gap reset; s_hideRing keeps it going to 0.
Two eased levels, grid and voice (0..1), updated once per ring draw: target 1 when shown (grid shown for Grid and Voice, voice for Voice), else 0. When the target changes: step = 0.16 opening, 0.2 closing. Each frame level moves by step toward target and clamps there; step *= 0.92 opening, 0.94 closing. Reset to 0 on the gap reset.
For each shown group (level > 0) and each part: x = rect left, y = rect top + (1-level)*0.5, alpha = colour alpha * level * 128 (max 128), rgb = colour * 0x7F, set colour words, slot bytes, changed = 1, flag 8. A part whose colour says "hidden" does not get flag 8.
Colours: fill<n>_*: cursor cell (.23,.27,.75,.9), else (.11,.11,.4,.8). edge<n>_*: cursor (1,.84,.08,1), else in use (.21,.88,.35,1), else hidden. back: (.11,.115,.455,1). Others (1,1,1,1). While Voice is open the grid keeps its state. When a cell is both cursor and in use show the cursor colour on the edge and make its fill (.13,.45,.45,.9) so both stay visible.
Draw order: do NOT write sprite byte +0x85 (it is the blend mode) and add no priority or flip switch. Sprites created later are drawn in front, so create the groups strictly in the order cs_ring, cs_grid, cs_voice; the parts are already stored back to front.
### Hand cursor
While the picker is open, each input call also calls 0x38C44C with a0 = word at 0x6925D4 (skip if 0), f12 = x, f13 = y, f14 = 0.08: x = cell left + 0.02, y = cell centre + 0.02; cell from its first fill part's left/top and its last fill part's right/bottom. Save/restore ctx.
### Input: unchanged from CS1.

## Report
Re-read your whole diff once against this spec. Reply in <= 25 lines: files touched, what you could not verify, where the spec did not match the code. State plainly that nothing was built.
