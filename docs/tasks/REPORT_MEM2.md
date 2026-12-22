Task MEM2

## A. Vulkan allocations by call site (`PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`)
- Lines 160-169: Added `ProbeVkSiteTotals` (`bytes`, `count`, `devBytes`) and `s_probeVkSiteTotals` map under `s_probeVkMemMtx`.
- Lines 208-219: Updated `probeVkAlloc` to store `probeBaseName(file)` as the site key and increment `s_probeVkSiteTotals[site]` (`bytes`, `count`, `devBytes`).
- Lines 227-242: Updated `probeVkFree` to look up the freed `VkDeviceMemory` in `s_probeVkMemMap`, decrement `s_probeVkSiteTotals` (`bytes`, `count`, `devBytes`, erasing when `count == 0`), and erase from `s_probeVkMemMap`.
- Lines 247-249: Added `PS2X_MEM2_STR_INNER` and `PS2X_MEM2_STR` two-level stringize macros and updated `vkAllocateMemory` macro to pass `__FILE__ ":" PS2X_MEM2_STR(__LINE__)`.
- Lines 5709-5738: Updated `logVkMemStatsInternal` (`[mem] vk:`) to sort `s_probeVkSiteTotals` descending by `bytes` and append up to the 6 biggest sites as `site=<basename:line>:<MB>MB(<count>)`.

## B. Free one-shot GPU textures early (`PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp`)
- Lines 149-160: Added `g_texOneShotAge` (default `60u`, env override `PS2X_TEX_ONESHOT_AGE`, `0` = old behaviour) and `g_texOneshotFreedTotal` atomic counter.
- Lines 166-167: Added `firstFrame = 0` and `useFrames = 1` to `RdContentGl`.
- Lines 696-697: Added `firstFrame = 0` and `useFrames = 1` to `RdTexEntry` (at the end with defaults).
- Lines 1687, 1693: Added `oneshotFreed=%llu` to the `[mem] tex:` log line.
- Lines 1775-1865: Updated `ps2xRdTexTickFrame` eviction loops for `g_texCache` and `g_glByContentId` to free entries when `age >= 600u` or `(g_texOneShotAge > 0u && useFrames <= 2u && age >= g_texOneShotAge)`, incrementing `g_texOneshotFreedTotal` when freed by the one-shot rule.
- `g_contentMap` rule: Applied. Entries in `g_glByContentId` freed by the one-shot rule are collected in `oneShotErasedCids` (when `g_contentBudgetBytes > 0`) and erased from `g_contentMap` into `erasedNow`, with the `g_erasedContentIds` / `g_contentErasedTotal` / `g_contentEraseEpoch` update moved outside the `totalRgbaBytes > g_contentBudgetBytes` check so epoch tracking stays accurate.
- Lines 2084-2085, 2267-2268, 2842-2843: Incremented `useFrames` when `lastFrame != curFrame` before updating `lastFrame = curFrame`.
- Lines 2290, 2906: Set `firstFrame = curFrame` and `useFrames = 1u` on `g_texCache.emplace` and `g_glByContentId.emplace`.

STATUS: DONE
