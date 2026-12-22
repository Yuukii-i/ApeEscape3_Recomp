Task MEM1

## Changes Made
1. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`ps2xRdDraw`, lines 3475-3487 and 5066-5070, marked `// FIX-MEM1`):
   - Added `bool texTicked = false;` and an RAII `RdTexTickGuard` at the start of `ps2xRdDraw` so `ps2xRdTexTickFrame()` runs on any early return (e.g., lines 3583 and 5062) on the same render thread after `g_rdMutex` is released.
   - On the normal path, `ps2xRdTexTickFrame()` still runs once right after `rdgfx::flushBatch()` (lines 5065-5070) and sets `texTicked = true`, so `RdTexTickGuard` does not call it a second time and no texture used by the current draw is freed.
   - No new log lines or environment switches added.

2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp` (`ps2xRdTexTickFrame`, lines 1735-1756, marked `// FIX-MEM1`):
   - Extracted local lambda `evictUnused(uint32_t minAge)` to run the existing 600-frame eviction pass (`evictUnused(600u)`).
   - After the normal pass, if `totalRgbaBytes > g_contentBudgetBytes && totalRgbaBytes > (g_contentBudgetBytes + g_contentBudgetBytes / 4ull)` (over budget and over 1.25x budget), runs `evictUnused(120u)` to evict entries unused for at least 120 frames, oldest first, down to `g_contentBudgetBytes`.
   - All evicted entries from both passes share the existing bookkeeping (`g_erasedContentIds` / `g_erasedContentOverflow`, `g_contentErasedTotal`, `g_contentEraseEpoch`, `g_regionCidCache`, `g_replaceFailed`, and `freeOwnedTexture` + `g_glByContentId.erase`).
   - No new log lines or environment switches added.

## Caller Check (`ps2_runtime.cpp`)
Checked the callers of `ps2xRdDraw` in `PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp`:
- `ps2_runtime.cpp:9510`: `rdClassic = g_rdFrameIsClassic.load(std::memory_order_acquire);`
- Raylib path (`ps2_runtime.cpp:9633-9637`): `ps2xRdDraw` is only called when `ps2xRdActive() && (s_rdShow || ps2xRdTakeoverOn()) && !rdClassic`. Otherwise (`ps2_runtime.cpp:9645-9650`), `DrawTexturePro` is used and `ps2xRdDraw` is not called.
- SDL/Vulkan path (`ps2_runtime.cpp:9902`, `9998`, `10214`): `ps2xRdDraw` is only called when `rdgfx_vk::active() && ps2xRdTakeoverOn() && !rdClassic` (and in the FG4 interpolation loop at `10214` inside that same branch). Otherwise (`ps2_runtime.cpp:10305` onward), `ps2xRdDraw` is not called.

Therefore, if `g_rdFrameIsClassic` is true (or takeover/active is false) while a story movie is presented, `ps2xRdDraw` itself is not called at all during those frames (not verified at runtime since no build/run was performed).

## Verification
- Not built or run (per task instructions: file tools only, no terminal commands, no build/run).

STATUS: DONE
