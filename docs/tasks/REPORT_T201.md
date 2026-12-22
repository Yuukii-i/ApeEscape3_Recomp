Task T201

Implemented cutscene-wide letterbox bars driven by the guest demo flag (`[obj+0x8a0]`):

1. `recomp_source/sub_005E8A30_0x5e8a30.cpp`:
   - Added the single-line `FIX-T201` hook directly after `#endif` (following `PS_LOG_ENTRY`) calling `ps2xNoteDemoObj(rdram, GPR_U32(ctx, 4))`.

2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - Added file-scope `static std::atomic<const uint8_t*> g_t201DemoFlag{nullptr};` and `void ps2xNoteDemoObj(uint8_t *rdram, uint32_t obj)` (`FIX-T201`): masks `obj &= 0x1FFFFFFFu`, checks `rdram != nullptr && obj != 0u && obj + 0x8a0u < 32 MiB`, stores `rdram + obj + 0x8a0u` (`std::memory_order_relaxed`), and when `PS2X_BARS_LOG=1` logs `[demo] obj=%x` on `obj` change (max 50 lines).
   - Updated the T200d letterbox signal logic used by `drawLetterboxBarsFromSignal`: reads `g_t201DemoFlag` and its byte once per rd frame via a `volatile uint8_t` read; when `PS2X_RD_BARS != 0` and the byte is non-zero, forces `lbSigActive = true` with fixed rows `y0 = 33`, `y1 = 417` (otherwise keeping the T200d signal rows). When `PS2X_BARS_LOG=1`, logs `[demo] active=%d` on change (max 200 lines).

No headers or CMake files were modified, and no build/run/commit commands were executed.

STATUS: DONE
