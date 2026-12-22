Task T181

## Summary of Implementation (`// FIX-T181`, `.cpp` only, no headers modified)

1. **`PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`**
   - Added `rdDofNativeOn()` reading `PS2X_RD_DOF` (default `1`; `0` restores today's skip).
   - Updated the DoF skip branch (~7644) to `if (rdDofSkipOn() && !rdDofNativeOn() && isDofBatch)` so DoF batches enter the 2D list when native DoF is on while preserving `g_ps2xCsDofMatchedTotal` / `rdOracleNoteDofMatch()`.
   - Gated `wantClearCheck`, `copyCand`, `wantSwapArmCheck`, `wantFxCheck`, `cg0`, and the `fxActive` FBP tracking block with `!isDofBatch` so DoF batches never affect frame cutting or FX detection.

2. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`**
   - Added `rdgfx_vk::createRenderableTexture(int w, int h)` creating a 1-mip `VK_FORMAT_R8G8B8A8_UNORM` image with `TRANSFER_SRC | TRANSFER_DST | SAMPLED` usage and linear/clamp sampler, and `rdgfx_vk::blitTextureRegion(...)` using `vkCmdBlitImage` (ending dynamic rendering when active just like `copyBackbufferToTexture` and transitioning layouts `SHADER_READ_ONLY_OPTIMAL` <-> `TRANSFER_SRC_OPTIMAL` / `TRANSFER_DST_OPTIMAL`; self-blits `srcTex == dstTex` route through a private scratch texture).
   - Exposed `rdgfx::blitTextureRegion` and `rdgfx::createRenderableTexture` (with `#else` stubs for non-SDL3 builds).

3. **`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`**
   - Declared `rdgfx::blitTextureRegion` and `rdgfx::createRenderableTexture` locally in `namespace rdgfx`.
   - Added `rdDofNativeOn()` (`PS2X_RD_DOF`, default `1`) and `rdClassifyDofBatch(...)` (`kDofCopy`, `kDofMask`, `kDofComposite`).
   - Added virtual GS buffer `V` (`s_dofVTexId`, 1024x1024) and per-frame scene snapshot `S` (`s_dofSTexId`, 512x448 captured once per frame on the first display-FBP COPY via `copyBackbufferToTexture(..., linear=true)`).
   - At all 4 `skip-dof` sites (`isRd3dBatchDrawable`, `draw2dUntil`, 3D draw loop, `deferred2d` loop): skipped only when `!rdDofNativeOn()`. In 2D (`draw2dUntil` and `deferred2d`), `kDofCopy` executes `execDofCopy` (per-sprite 6-vert bbox -> `blitTextureRegion` into `V`, linear filter, without drawing to backbuffer), `kDofMask` draws via `emit2dBatch`, and `kDofComposite` draws via `emit2dBatch` with `V` bound in both `resolve2dTexId` and `emit2dBatch` texture selection (and bypassed `skip-fbFeedback` for DoF batches).
   - Extended `alphaOnlyFix0` in `emit2dBatch` to also match `ALPHA 0x64` with `FIX 0` when `rdDofNativeOn()` is active.
   - Added periodic 300-frame log: `[dof] copies=%u composites=%u masks=%u snap=%u blitFail=%u`.

4. **Blend & Backbuffer Alpha Check (Item 4)**
   - `computeRdBlend` (lines 2864-2871) **already supports `Ad`** (`c == 1u`): it maps `As` (`2`) -> `Ad` (`4`, `BlendFactor::DstAlpha`) and `1-As` (`3`) -> `1-Ad` (`5`, `BlendFactor::OneMinusDstAlpha`). (`0x44` itself has `c == 0u` `As`; `c == 1u` is `Ad`.)
   - **Backbuffer alpha PS2 scale (`0x80 = 1.0`)**: `RdVert::rgba` is uploaded as normalized `UnsignedByte` (`0..255` -> `0.0..1.0`), and `applyRdBlend` uses `srcAlpha = One, dstAlpha = Zero`, so writing raw vertex alpha `0x80` with `fixAlpha = -1.0f` would store `128/255` (~0.502) in the backbuffer instead of `1.0`. Fixed in `emit2dBatch` (`alphaOnlyFix0` for `0x64` when `rdDofNativeOn()`) by setting `fixAlpha = std::min(static_cast<float>(g_rdGpu.local2dScratch[b0.first].rgba[3]) / 128.0f, 1.0f)`, so `MASK` writes `As / 128` clamped to `1.0` and `(Cs - Cd) * Ad + Cd` uses `Ad / 128` clamped to `1.0`.

## Verification
- Not built or run per task instructions (`DO NOT run the game, build or commit`).

STATUS: DONE