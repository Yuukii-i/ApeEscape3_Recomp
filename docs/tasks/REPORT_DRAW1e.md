Task DRAW1e

Implemented all four items in the specified source files without running any terminal commands or builds:

1. `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` (`drawBuildMaterialAndPassPacket`):
   - Added switch cases `0x3BD26Cu` (`0x40`), `0x3BD270u` (`0`), `0x3BD2A8u` (`0x54`), `0x3BD2B0u` (`0x58`), and `0x3BD2B8u` (`0x52`), keeping the jump table read at `0x00721618` and the `default` fallback.

2. `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` (`drawBuildMaterialAndPassPacket` default case and `drawBuildObjectHeaderPacket` fallback):
   - Replaced single `fn(...)` calls with `PS2_DCALL(0x003BD238u, 0x003BBFFCu)` and `PS2_DCALL(0x003BCC50u, 0x003BBAF0u)` with `$ra` set to `0x003BBFFCu` and `0x003BBAF0u` respectively.
   - Preserved `g_ps2xSuppressCheckpoint` handling and `$sp`/`$ra` restoration, and added one-time `ps2xSafeLog` logging if `PS2_DCALL` returns `false`.

3. `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (`cap` command):
   - Added optional `[blend|uv]` filter parsing to `cap <pc> <skip> <count> [blend|uv]`.
   - Added `capReadU32` (masks `0x1FFFFFFFu`, bounds-checked against `PS2_RAM_SIZE`) and `capMatchesFilter` for `0x003BBB50u` (`n` clamped to 256) matching `blend` (`[mat+0x24]` in `{1, 3..15, 19..35}`) and `uv` (`[[item+8]+0x10] != 0 || [[item+8]] != 0`).
   - With a filter active, only matching calls advance `skip`/`count`, stride is `1`, the armed log prints `filter=<blend|uv|none>`, and each capture logs the matching types.

4. `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp` (`PS2DebugPanel::initialize`):
   - Applied `PS2X_PANEL_HIDE=1` once to set `m_visible = false` on startup while leaving F1 toggle and default behavior unchanged.

STATUS: DONE