Task MEM2b

## Changes Made (marked `// FIX-MEM2b`)
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (lines 1566-1569):
  Added `void rdForgetTexParams(unsigned int texId)` right after `rdBindTex`, calling `g_rdc.invalidateTex(texId)` (which clears `g_rdc.bound` if equal, sets `g_rdc.texParamsVec[texId] = 0u` when `texId < kFastTexCap` and `texId < texParamsVec.size()`, and otherwise calls `g_rdc.texParams.erase(texId)`).
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp`:
  - Line 30: Added `extern void rdForgetTexParams(unsigned int texId);`.
  - Line 230: Called `rdForgetTexParams(glId);` in `freeOwnedTexture` right before `rdgfx::freeTexture(glId);`.

## Threading
- `rdForgetTexParams` is called from `freeOwnedTexture` via `ps2xRdTexTickFrame` and `ps2xRdGetTexture` on the main/render thread (same thread as `rdBindTex`). `ps2xRdNoteDraw` (GS thread) does not free textures or access `g_rdc`.

## `rd_gfx_vk.cpp` ID Reuse & Default Filter
- **Are texture IDs reused?** Yes. `s_vk.textures` is a `HandleTable<GpuTexture>` (`rd_gfx_vk.cpp` lines 494-544). `freeTexture` (line 4761) calls `s_vk.textures.erase(texId)`, which pushes `texId` onto `freeList` (`freeList.push_back(id)`). `createTextureRGBA8` (line 4750) calls `createTexture2DInternal` -> `s_vk.textures.allocate(...)` (line 4740), which pops `freeList.back()` when non-empty, immediately reusing freed IDs (LIFO).
- **What filter/wrap does a new texture start with?** `createTextureRGBA8` passes `SamplerKey{}` to `createTexture2DInternal` (line 4758). `SamplerKey` (lines 352-357) defaults to:
  - `minFilter = rdgfx::TextureFilter::Nearest` (sharp)
  - `magFilter = rdgfx::TextureFilter::Nearest` (sharp)
  - `wrapS = rdgfx::TextureWrap::Repeat`
  - `wrapT = rdgfx::TextureWrap::Repeat`

## Other Free Sites in `rd_texture.cpp`
- Inspected all 3130 lines of `rd_texture.cpp`. There are no direct `rdgfx::freeTexture` calls outside `freeOwnedTexture`. All 4 texture-free call sites in `rd_texture.cpp` (lines 1791, 1809, 1877, 2180 in original / +2 shifted) already go through `freeOwnedTexture`.

STATUS: DONE
