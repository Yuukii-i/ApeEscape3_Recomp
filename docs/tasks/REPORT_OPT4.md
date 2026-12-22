Task OPT4

## Summary
Implemented all four parts (A, B, C, D) across the three specified `.cpp` files, marked with `// PERF-OPT4` (and `/* PERF-OPT4 */` inside multi-line macros). No headers were modified, and no build or runtime execution was performed per instructions.

## Part A: Scratchpad access must not flush cycle accounting
File: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`
- Moved `if (sprFastAddr<T>(vaddr)) { ... }` before `acctFlushForIo(vaddr)` in:
  - `PS2Runtime::Load8` (kept `PROBE-IJ` counter first)
  - `PS2Runtime::Load16` (kept `PROBE-IJ` counter first)
  - `PS2Runtime::Load32`
  - `PS2Runtime::Load64`
  - `PS2Runtime::Load128` (kept `vaddr & 15u` unaligned handling before `sprFastAddr<__m128i>(vaddr)`)
  - `PS2Runtime::Store8` (kept `PROBE-IJ` counter first)
  - `PS2Runtime::Store16` (kept `PROBE-IJ` counter first)
  - `PS2Runtime::Store32`
  - `PS2Runtime::Store64`
  - `PS2Runtime::Store128` (kept `vaddr &= ~15u` first)

## Part B: Scratchpad fast path in the hand-written graphics file
File: `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp`
- After the `#include` block (after line 19, lines 21-329):
  - Added `static inline` helpers `gfxRd8..gfxRd128` and `gfxRdP8..gfxRdP128` with RAM fast path -> scratchpad fast path (`(_addr & 0xFFFFC000u) == 0x70000000u && (_addr & (SIZE-1u)) == 0u`) -> `ps2Rd*` / `ps2RdP*`.
  - `#undef`ed and redefined `READ8..READ128` and `READ8P..READ128P` to call `gfxRd*` / `gfxRdP*`.
  - `#undef`ed and redefined `WRITE8..WRITE128` and `WRITE8P..WRITE128P` with the scratchpad fast-path branch (`std::memcpy` / `_mm_storeu_si128` on `runtime->memory().getScratchpad() + (_addr & 0x3FFFu)`), without setting `ctx->pc` on P variants for scratchpad.
- Checked line 17653 area: only `S32`/`G32`/`G64` are `#undef`ed there, so no conflict.

## Part C: VU0 flag helper
File: `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`
- Extracted the `PROBE-M3` watchdog block from `ps2x_vu0_flags` into `static __declspec(noinline) void vu0FlagsWatchCold(R5900Context *ctx, __m128 res, int laneMask)`.
- Replaced the function-local `s_vu0Watch` with file-scope `static const bool g_vu0Watch` initialized from `std::getenv("PS2X_VU0_WATCH")` and guarded the cold call with `if (g_vu0Watch) [[unlikely]]`.
- Replaced the `rv` lambda in `ps2x_vu0_flags` with `static constexpr uint8_t kRv[16] = {0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15};`.

## Part D: Fast pre-scan of VIF1 chains
File: `PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp`
- Near line 763: added `g_vif1ScanCheck` (`PS2X_SCAN_CHECK=1`), `g_vif1ScanMismatch`, and `static bool vif1ChainTouchesSpr(const uint8_t *rdram, uint32_t chcr, uint32_t tagAddr, uint32_t asr0, uint32_t asr1)` matching `walkNew` scan-only tag rules, ASR call/ret stack, `kMaxChainTags`, `irq && tieEnabled`, and returning `true` for any non-RAM tag or unknown tag id.
- Replaced the `s_vif1WalkChain` scan-only call at the VIF1 kick pre-scan site with `vif1ChainTouchesSpr(m_rdram, chcr, tagAddr, asr0, asr1)`, keeping `pTicks` / `copierPrescanTicks` / `copierPrescanChains` counters, adding `g_vif1ScanCheck` comparison, and appending `scan_mismatch=%llu` to the `[gc]` log line.

STATUS: DONE
