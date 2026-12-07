Task T84

## Summary of Changes (`PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp`, marked `// FIX-T84`)
1. Added `unsigned int glId = 0u;` to `Rd6RegionEntry` and `g_regionSharedGlIds` (`std::unordered_set<unsigned int>`) with helpers `isSharedRegionTexture(unsigned int glId)` and `freeOwnedTexture(unsigned int glId)`.
2. Updated `rd6TryRegionReplace`:
   - If `entry.glId != 0u`, immediately increments `g_replacedSinceLog` and returns `entry.glId` without `LoadImage`, CPU buffer allocation, or GL calls (rows below `entry.rows` remain from the first matching variant; `entry.bad` remains latched on load/size/create failures).
   - On first successful build, stores `entry.glId = glId`, inserts `glId` into `g_regionSharedGlIds`, keeps the once-per-entry `[texrep] region match` log, and adds `[texrep] region texture built %s %ux%u`.
3. Checked renderer teardown / GL context loss paths across `rd_texture.cpp`, `rd_gfx.h`, `rd_gfx_vk.h`, and `rd_view.cpp`: no renderer teardown or GL context loss reset path exists for `rd_texture.cpp` caches.

## Destroy / Update Sites Found and Handling
- `ps2xRdTexTickFrame()` (`g_texCache` 600-frame eviction, `rd_texture.cpp:1573`): replaced direct `rdgfx::freeTexture(it->second.glId)` with `freeOwnedTexture(it->second.glId)`. Shared region IDs are not freed; the `g_texCache` record is erased cleanly.
- `ps2xRdTexTickFrame()` (`g_glByContentId` 600-frame eviction, `rd_texture.cpp:1585`): replaced direct `rdgfx::freeTexture(it->second.glId)` with `freeOwnedTexture(it->second.glId)`. Shared region IDs are not freed; the `g_glByContentId` record is erased cleanly.
- `ps2xRdGetTexture()` (`g_texCache` `contentHash` update before `rd6Upload`, `rd_texture.cpp:1973`): replaced direct `rdgfx::freeTexture(it->second.glId)` with `freeOwnedTexture(it->second.glId)`. If the old ID was a shared region texture, the reference is dropped without freeing; if it was a normal texture, it is freed before assigning the new `rd6Upload(...)` result. Transitions between shared and normal textures leak neither and double-free neither.
- `ps2xRdGetTexture()` (new `g_texCache` entry, `rd_texture.cpp:1989`) and `ps2xRdGetTextureForBatch()` (new `g_glByContentId` entry, `rd_texture.cpp:2476`): both insert new entries (no old `glId` destroyed); subsequent eviction or content update goes through `freeOwnedTexture`.
- `rdBindTex()` (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:1235-1274`): only updates sampler wrap/filter parameters and binds the texture; does not destroy or overwrite pixel data.

## Verification
- Not built or run (shell/terminal commands and running the game are disallowed in this headless run).

STATUS: DONE
