# Task OPT4: three speed fixes in runtime .cpp files (implement this now)

FIRST RULE: edit ONLY the three .cpp files named below. NO header (.h) changes. DO NOT build, DO NOT run the game, DO NOT drive PCSX2, no git. Use ONLY file read and file edit tools: NEVER run any terminal/shell command (it is auto-denied and stops you). You have no search tool: use the exact line numbers given (they are current). Mark every changed line `// PERF-OPT4`. Behaviour must stay identical.

## A. Scratchpad access must not flush cycle accounting (PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp)
- `acctFlushForIo` (line 5524) flushes when `(vaddr & 0x1FFFFFFF) >= 0x10000000`; scratchpad 0x70000000 masks to 0x10000000, so every scratchpad access flushes accounting (timers + IOP run). Scratchpad has no side effects (see comment at 7604).
- In Load8/16/32/64/128 and Store8/16/32/64/128 (lines 7612, 7633, 7654, 7684, 7713, 8040, 8060, 8080, 8110, 8137) move the `if (sprFastAddr<T>(vaddr)) {...}` block so it runs BEFORE the `acctFlushForIo(vaddr)` line. Keep the PROBE-IJ counter line first. In Load128 keep the unaligned handling (`vaddr & 15u` block at 7746) before the scratchpad test, as now. Nothing else in these functions changes.

## B. Scratchpad fast path in the hand-written graphics file (PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp)
- After the includes (after line 19) add `#undef` + redefinitions of READ8/16/32/64/128, READ8P..READ128P, WRITE8..WRITE128, WRITE8P..WRITE128P. Copy the current definitions from PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h lines 1174-1300 (read them, do not edit that header) and add ONE extra branch between the RAM test and the slow call:
  `else if ((_addr & 0xFFFFC000u) == 0x70000000u && (_addr & (SIZE-1u)) == 0u)` -> direct memcpy / _mm_storeu/_mm_loadu on `runtime->memory().getScratchpad() + (_addr & 0x3FFFu)` (SIZE = access size in bytes). P variants do NOT set ctx->pc on this branch (scratchpad never faults).
- Reads keep the macro's current expression form (the READ macros call ps2Rd*; write small `static inline` file-local functions `gfxRd8..gfxRd128`, `gfxRdP8..gfxRdP128` doing RAM test -> scratchpad test -> existing ps2Rd*/ps2RdP* call, and point the macros at them).
- Check line 17653 area: if the file later #undefs or redefines any of these macros, keep that working.

## C. VU0 flag helper (PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp line 7767 `ps2x_vu0_flags`)
- Called after every VU0 macro op. Move the whole PROBE-M3 watchdog block (from line 7776 to the end of the function) into a new `static __declspec(noinline) void vu0FlagsWatchCold(R5900Context*, __m128, int)`.
- Replace the function-local `static const bool s_vu0Watch` with a file-scope `static const bool g_vu0Watch = ...getenv("PS2X_VU0_WATCH")...;` (no per-call guard), and call the cold function only `if (g_vu0Watch) [[unlikely]]`.
- Replace the `rv` lambda with a 16-entry `static constexpr uint8_t` lookup table (same mapping). Results must be bit-identical.

## D. Fast pre-scan of VIF1 chains (PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp)
- Lines 3612-3641: before handing a VIF1 chain to the worker, the game thread runs `s_vif1WalkChain` in scan-only mode (t_vif1ScanOnly) only to learn if any tag or payload touches the scratchpad (t_vif1ScanHitSpr). That goes through std::function and the full walker (lines 3191-3575), costing 0.44 ms per frame.
- Write a member-free `static bool vif1ChainTouchesSpr(const uint8_t *rdram, uint32_t chcr, uint32_t tagAddr, uint32_t asr0, uint32_t asr1)` near line 763 that follows EXACTLY the same tag rules as walkNew in scan-only mode (read lines 3268-3575: tag id handling, ASR call/ret stack, end tags, IRQ+TIE stop, kMaxChainTags, and every place scanOnly sets t_vif1ScanHitSpr or breaks). Any case it cannot decide cheaply (tag outside RAM, unknown id, translateAddress needed) returns true (= use the existing synchronous path; always safe).
- Replace the call at line 3625 with this function, setting t_vif1ScanHitSpr from its result. Keep the timing counters.
- Check mode: env `PS2X_SCAN_CHECK=1` (read once into a file-scope static) also runs the old scan and counts disagreements where the new answer is false but the old is true in a `static std::atomic<uint64_t>`, printed in the existing `[gc]` log line (line 3646) as `scan_mismatch=N`.

## Report
Write docs/REPORT.md: per part, exact lines changed and anything you could not do.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task OPT4`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK OPT4 FINISHED ===` (or `=== TASK OPT4 BLOCKED ===`) on its own line.
