Task T201b

Implemented multi-object demo flag tracking in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:

1. Replaced `g_t201DemoFlag` with an append-only 16-entry atomic table (`kT201MaxDemoObjs = 16u`, `T201DemoObjEntry g_t201DemoObjs[16]`, `std::atomic<uint32_t> g_t201DemoObjCount{0u}`).
   - `ps2xNoteDemoObj(uint8_t *rdram, uint32_t obj)` masks `obj &= 0x1FFFFFFFu`, validates `rdram != nullptr && obj != 0u && obj + 0x8a0u < 32 MiB`, linearly scans existing entries up to `g_t201DemoObjCount` to avoid duplicates, ignores new entries when full (`>= 16`), stores `obj` and `flagPtr` (`rdram + obj + 0x8a0u`) with release ordering, and increments `g_t201DemoObjCount`.
   - When `PS2X_BARS_LOG=1`, logs `[demo] add obj=%x n=%u` on add (max 50 lines).

2. Updated the per-rd-frame `demoActive` check to iterate over all `g_t201DemoObjCount` entries, reading each `flagPtr` once per frame via a `volatile uint8_t` read and setting `demoActive = true` if any entry's byte is non-zero.
   - Kept fixed rows `33` / `417` and `PS2X_RD_BARS=0` gating (`s_rdBarsOn`) unchanged.
   - When `PS2X_BARS_LOG=1`, logs `[demo] obj=%x flag=%u` whenever an entry's byte changes (max 300 lines), in addition to `[demo] active=%d` on change.

No headers or CMake files were modified, and no build, run, or commit commands were executed.

STATUS: DONE
