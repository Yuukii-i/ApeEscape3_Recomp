# Task ITM1: each character finds their own life jacket

Implement this now. One file: `PS2Recomp/ps2xRuntime/src/lib/dev/player_registry.cpp`. No header edits, no other file,
do not build, do not run the game, do not commit. Mark changes `// FEAT-ITM1`.

## Ground truth
- Item maker: guest function `0x4D3474`, `a1` = item number. Number 9 is the life jacket. It takes the model name from a table
  entry that points at the text `itm_1up_boy` at `0x6DEA38` (11 letters + zero, 16 bytes free there); when the main character word
  `0x649910` is 1 (girl) it uses another text, `itm_1up_girl`. The name is looked up during the call.
- Our replacement package `static/character.pck.sz` holds two more models with names of the same length: `itm_1up_spk`, `itm_1up_jim`.
- `const char *ps2xCurrentWho(const uint8_t *rdram)` (dev_console.cpp) gives `kei`, `yumi`, `spike`, `spike_ae2` or `jimmy`; it can be null.
- `ps2xReplacementInstalled("static/character.pck.sz")` tells whether our package was really put in.
- Largest free block of the game's memory: `h = u32(0x744DB4)`, first node `n = u32(h)`, next = `u32(n)`, size = `u32(n+8) * 128` bytes,
  list ends when `n == h`.

## Behaviour
1. Hook `0x4D3474` in `ps2xPlayerRegistryInstall` (same way as the body name hook, its own original pointer). The registry must install this
   hook also when no body is registered, and a failure of one hook must not stop the other.
2. At function entry only (`ctx->pc == 0x4D3474`) and only when `a1 == 9`: write the 11 letters at `0x6DEA38`:
   `itm_1up_spk` for `spike` and `spike_ae2`, `itm_1up_jim` for `jimmy`, else `itm_1up_boy`. Not installed: always `itm_1up_boy`.
   Write only when the bytes there now are one of these three names; anything else = leave it, log once. Then call the original as usual.
   Resumes (other pc) go straight to the original.
3. Log once per change: `[item] life jacket '<name>'`.
4. In the same place (item 9) log at most once per different stage-independent value drop: when the largest free block is smaller than the
   smallest seen so far by 64 KB or more: `[item] memory: largest free block <n> KB`. Guard the walk: stop after 20000 nodes or when a pointer
   is outside `0x100000..0x1FFFFFF`; never write.
5. `PS2X_LIFE_ITEM=0` turns points 2 to 4 off.

## Reply (10 lines at most)
Line ranges, deviations, risks.
