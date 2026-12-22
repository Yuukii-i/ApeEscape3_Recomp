Task T185

## Probe Implementation (`PROBE-T185` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`)
- Added `t185Mask()` (reads `PS2X_T185` once via `ps2xLoadConfig()` + `std::getenv` + `std::strtoul`) and `s_t185CompositesDrawn` (`rd_view.cpp:529-539`).
- Applied `PS2X_T185` bitmask to `kDofComposite` in `emit2dBatch` (`rd_view.cpp:8042-8045`, `8088-8105`, `8138`, `8296-8336`):
  - Bit `1`: early return in `emit2dBatch` before any state/draw call (composites not drawn).
  - Bit `2`: bypasses `alphaOnlyFix0`, sets `fixAlpha = 0.5f` and `blendState = 1 + 2 * 128 + 3 * 16` (`SrcAlpha`, `OneMinusSrcAlpha`, `Add` -> `Cs*0.5 + Cd*0.5`).
  - Bit `4`: skips texture lookup/binding for `kDofComposite` so `uTex = 0` (vertex colour only) with normal blend.
  - Bit `8`: forces `rdSetMaskPacked(8)` (RGB write OFF, Alpha write ON) around `rdgfx::drawArrays` (including after `rdApplyAfailWrites` in the `afail` path) and restores the previous mask afterwards.
- Bit `16`: in `execDofCopy` (`rd_view.cpp:7175`, `7199-7229`), when `t185Mask() & 16u` is set, `copyBackbufferToTexture` into `s_dofSTexId` runs only once per frame (`!t185SnappedThisFrame || s_dofSTexId == 0u`), undoing T184 per-copy freshness.
- Added `[t185] mask=0x%x composites=%u` log line every 300 frames (`rd_view.cpp:11702-11705`).

## Code Reading Analysis

### 1. How `rd` computes `As` for `ALPHA 0x44`, `tex0 0x6a8022a00`, vertex alpha `0x3f`
- `tex0 = 0x6a8022a00`:
  - `tccVal = (tex0 >> 34) & 1 = 1` (RGBA texture alpha enabled) (`rd_view.cpp:8230`).
  - `tfxVal = (tex0 >> 35) & 3 = 0` (`MODULATE`) (`rd_view.cpp:8228`).
- In `rd_view.cpp`:
  - `ALPHA 0x44` (`a=0, b=1, c=0, d=1`) is decoded by `computeRdBlend` (`rd_view.cpp:2937, 2965-2974`) to `sfk=2 (SrcAlpha), dfk=3 (OneMinusSrcAlpha), eqk=0 (Add)` (`blendState = 305`) and `fixAlpha = -1.0f` (`c != 2`). `alphaOnlyFix0` (`rd_view.cpp:8073-8076`) is false for `0x44`.
  - Vertex colour attribute 1 is uploaded as normalized `UnsignedByte` (`rd_view.cpp:3298`), so vertex alpha `0x3f` (63) becomes `vCol.a = 63.0 / 255.0`.
- In `rd.frag`:
  - `t_a_ps2 = t.a * 255.0` (`rd.frag:48`), `vc_a = vCol.a * 255.0` (`rd.frag:50`, here `63.0`).
  - For `uTfx == 0` and `uTcc != 0` (`rd.frag:51-53`):
    `a_ps2 = t_a_ps2 * vc_a / 128.0;` (PS2 modulate divides by `128.0`, i.e. 1x at `128`, not 2x; `rgb = t.rgb * vc_rgb / 128.0` at `rd.frag:52`).
  - `finalColor.a` (`rd.frag:82`): since `pc.uFixAlpha < 0.0`, `As = min(a_ps2 / 128.0, 1.0) = min((t_a_ps2 * 63.0 / 128.0) / 128.0, 1.0)`.

### 2. What alpha `rd`'s 3D draws leave in the backbuffer (and in `V` after a copy)
- Frame start clears box alpha to `0.0` (`rd_view.cpp:7104-7109`).
- For 3D draws, `applyRdFbmsk` (`rd_view.cpp:3189-3226`, `9460`, `9733`) sets the colour/alpha write mask from `frame >> 32` (and DATE `blendState >= 1 + 6*128` clears alpha write at `rd_view.cpp:9466-9470`, `9737-9741`).
- Whenever alpha write is enabled, `applyRdBlend` (`rd_view.cpp:3272`) sets alpha blend factors to `One, Zero, Add`, so both blended and unblended 3D draws overwrite backbuffer alpha directly with `finalColor.a = min(a_ps2 / 128.0, 1.0)` (or `uFixAlpha` when `c == 2`) (`rd.frag:82`).
- `execDofCopy` (`rd_view.cpp:7193-7194`, `7246-7247`) snapshots the backbuffer to `s_dofSTexId` and blits to `s_dofVTexId` (`V`), so `V`'s alpha channel holds those backbuffer alpha values.

### 3. How `AFAIL RGB_ONLY + ATST NEVER` is handled for 2D (`FEAT-RD30`)
- For `TEST 0x33001`: `ate = 1`, `atst = 0` (`NEVER`), `afail = 3` (`RGB_ONLY`).
- `draw2dUntil` (`rd_view.cpp:8543`) only skips `atst == 0u && afail == 0`, so `afail == 3` is not skipped.
- `emit2dBatch` sets `atstVal = (atst == 0u) ? 1 : atst` (`rd_view.cpp:8108`), so `pc.uAtst == 1` (`ALWAYS`) and `rd.frag:69-81` does not discard.
- `emit2dBatch` enters `if (afail != 0)` -> `if (atst == 0u)` (`rd_view.cpp:8279-8290`) and calls `rdApplyAfailWrites(3, zOff, sMask)` (`rd_view.cpp:3253-3257`), which sets `rdSetMaskPacked(baseMask & 7)` (RGB write ON, alpha write OFF) and `rdDepthMask(false)`, draws once, and restores `sMask` and `sDepth` (`rd_view.cpp:8302-8303`).

### 4. Could the 2D pipeline for `0x44` write 0 colour?
- `atst NEVER` does **not** discard or force black: `uAtst` is forced to `1` (`ALWAYS`, `rd_view.cpp:8108`), so `rgb` is computed normally (`t.rgb * vc_rgb / 128.0`, `rd.frag:52`).
- `ALPHA 0x44` uses `SrcAlpha, OneMinusSrcAlpha, Add` (`rd_view.cpp:2937, 3272`), so `Cd` is multiplied by `1.0 - As`.
- With `vc_a = 0x3f = 63` and `t_a_ps2 <= 255.0`, `As = min((t_a_ps2 * 63 / 128) / 128, 1.0) <= 0.9805`, so `1 - As >= 0.0195` per pass. It does not set `Cd` factor to `0` on a single pass, though if `V` has `t.rgb == 0` (black) and high `t.a` (e.g. `~255`), `Cd * (1 - As)` attenuates by ~50x per pass (reaching `0` in 8-bit after 2-3 passes), whereas if `V` has `t.a == 0`, `As == 0` and `Cd` is unchanged.

STATUS: DONE
