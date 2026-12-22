Task T189

## 1. Changes Made (`PROBE-T189`)
Edited `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (`.cpp` only, no headers modified):

- **`t182OpenDofLog`**: Added `,rd_isdof,fate` to the `logs/dof_ops.csv` header.
- **`logT182DofBatch`**:
  - Added `const char *fate` parameter and evaluated `rdIsDof = rdIsDofSkipBatch(b.prim, b.tex0, b.frame, b.alpha, b.test)`.
  - Added `fullAbeUntex` check: `((b.prim >> 6) & 1ull) != 0ull` (ABE set), `((b.prim >> 4) & 1ull) == 0ull` (TME clear), and vertex bbox clamped to `[0, 512] x [0, 448]` covering `>= 0.90f * 512.0f * 448.0f`.
  - Updated the filter so `fullAbeUntex` batches are also logged on `frames % 120 == 0` (when `PS2X_T182_LOG=1`), preserving full 64-bit hex `frame_reg`, `tex0`, `alpha`, `test`, `zbuf` (`0x%llx`) and appending `rd_isdof` (`0`/`1`) and `fate`.
- **`draw2dUntil`**:
  - Computed `t189DofKind = static_cast<int>(rdClassifyDofBatch(b0.prim, b0.tex0, b0.frame, b0.alpha, b0.test))` at the top of the main 2D loop before any skip decision.
  - Logged every exit path (`skip-allow2dIdx`, `skip-abeFilter`, `skip-texFilter`, `skip-count0`, `swirl-mask`, `sun-apply`, `skip-fbFeedback`, `skip-dof`, `dof-copy`, `skip-copybuf`, `skip-pauseBlur`, `skip-atstNever`, `skip-ztstNever`, `skip-scissor`, `deferred-late`, `deferred-late-dim`, and `drawn` before `emit2dBatch`).

## 2. Code-Reading Analysis

### Comparison: `rdIsDofSkipBatch` (`rd_view.cpp` vs `gs_frontend.cpp`) and `rdClassifyDofBatch`
- **`rd_view.cpp` `rdIsDofSkipBatch` (lines 2093–2101)**:
  - Branch 1 (`((prim >> 4) & 1ull) == 0ull`): returns `(((prim >> 6) & 1ull) != 0ull) && ((alpha & 0xFFull) == 0x64ull) && (((alpha >> 32) & 0xFFull) == 0ull) && ((test & 0x300Full) == 0x1001ull)`.
- **`gs_frontend.cpp` `rdIsDofSkipBatch` (lines 643–651)**:
  - Branch 1 (`((prim >> 4) & 1ull) == 0ull`): **identical** 4-part condition (`ABE != 0`, `ALPHA & 0xFF == 0x64`, `FIX == 0`, `TEST & 0x300F == 0x1001`).
- **`rd_view.cpp` `rdClassifyDofBatch` (lines 487–496)**:
  - Branch 1 (`((prim >> 4) & 1ull) == 0ull`): uses the **exact same** 4-part condition to return `kDofMask` (`2`), otherwise `kDofNone` (`0`).

**Which condition differs for a batch like `prim=0x46`?**
None of the C++ predicates in the first branch differ between the three functions. Since `cs_draws2d.csv` already showed `prim=0x46` (so `TME=0` and `ABE=1` hold), if `gs_frontend.cpp` drops those batches while `rd_view.cpp` neither classifies them as `kDofMask` (`masks=0`) nor skips them in `rdIsDofSkipBatch` (when `PS2X_T188=8` sets `rdDofNative2dOn() == false`), the `Rd2DBatch` fields in `rd_view.cpp` must differ in at least one of:
1. `(alpha & 0xFFull) != 0x64ull`,
2. `((alpha >> 32) & 0xFFull) != 0ull` (`FIX != 0`), or
3. `(test & 0x300Full) != 0x1001ull` (e.g., `ATST`, `ATE`, or `AFAIL` differs on the `Rd2DBatch` snapshot).

### How `emit2dBatch` (`rd_view.cpp` lines 8062–8458) Draws It Today & Why It Can Produce Black
1. **Colour mask (`applyRdFbmsk` + `alphaOnlyFix0`)**:
   - `applyRdFbmsk(b0.frame, true, partialMask)` sets `g_rdMaskCur` from `frame >> 32` (`FBMSK`).
   - `alphaOnlyFix0` (lines 8156–8160) is only true if `ABE != 0`, `FIX == 0`, and `(alpha & 0xFF)` is `0x68` (or `0x64` when `rdDofNative2dOn()` is true).
   - If `alphaOnlyFix0` is **false** (which happens whenever `PS2X_T188=8` disables `rdDofNative2dOn()` on an `0x64` batch, OR when `alpha & 0xFF` is not `0x64`/`0x68`, OR when `FIX != 0`), RGB writes are **not** masked off by `alphaOnlyFix0` (lines 8170–8178 are skipped).
   - If `alphaOnlyFix0` is **true**, `rdSetMaskPacked(savedMaskFix0 & 8)` masks RGB off (alpha-only write) and disables blending (`blendState = 0`). For `rgba = 0x80808000` (`rgba[3] = 0`), `fixAlpha = 0.0f` (when `0x64`), writing `0` across the entire screen's destination alpha (`Ad = 0`), which breaks any subsequent `DstAlpha` / `OneMinusDstAlpha` / `DATE` pass.
2. **Blend state (`computeRdBlend` + `applyRdDate` + `applyRdBlend`)**:
   - When `alphaOnlyFix0` is false, `computeRdBlend` (lines 2968–3027) decodes `ALPHA` (`a, b, c, d`) and sets `blendState`; `applyRdDate` (lines 3031–3042) keeps `blendState` unchanged when `ABE` is set.
   - In `applyRdBlend` (lines 3310–3329), colour blending uses `glf(sk), glf(dk)` with `eqk`, while alpha blending is always `SrcAlpha=One, DstAlpha=Zero` (overwriting `Ad` with `finalColor.a`).
   - If `ALPHA` is e.g. `0x44` / `0x00` / `0x64` with `FIX != 0` / unsupported (`blendState = 0`), or `c=1` (`Ad` which is 0), or `d=0` (`Cs`), RGB on the full-screen quad is blended/written directly into the backbuffer (and/or `Ad` is overwritten to `0`).
3. **`afail` path (`rdApplyAfailWrites`, lines 8115–8117, 8368–8399, 3291–3308)**:
   - If `ATE=1, ATST != 1, AFAIL != 0`:
     - When `atst == 0` (`NEVER`, e.g. `test & 0x300F == 0x1001` with `afail=1`), `emit2dBatch` calls `rdApplyAfailWrites(afail, zOff, sMask)` and draws once (`g_rdAfailNever`).
     - `rdApplyAfailWrites(1, ...)` (`FB_ONLY`) sets `rdSetMaskPacked(sMask)` (restoring whatever `FBMSK` / `alphaOnlyFix0` mask was active in `sMask`) and `rdDepthMask(false)`.
     - `rdApplyAfailWrites(2, ...)` (`ZB_ONLY`) sets `rdSetMaskPacked(0)` and `rdDepthMask(zOff)`.
     - `rdApplyAfailWrites(3, ...)` (`RGB_ONLY`) sets `rdSetMaskPacked(sMask & 7)` (writing RGB, masking alpha) and `rdDepthMask(false)`.
   - Thus, whenever `alphaOnlyFix0` is false and `afail == 1` or `3` (or `afail == 0` with `atst != 0`), the full-screen quad writes to RGB and/or zeroes `Ad`, and if `PS2X_T188=8` or `alpha/test` differs from the `kDofMask` pattern, `emit2dBatch` draws all three full-screen quads onto the backbuffer.
4. **Depth (`use2dZ`, `zWrite2d`, `zAlways2d`, lines 8118–8154)**:
   - `use2dZ` enables `DepthFunc::Lequal` + depth test when `ZTE=1` and `ZTST` is `2` or `3` (unless `forceNoZ`).
   - `zWrite2d` is true when `!((b0.zbuf >> 32) & 1ull)` (`ZMSK == 0`). If `zWrite2d && !use2dZ`, `zAlways2d` sets `DepthTest(true)`, `DepthMask(true)`, `DepthFunc::Always` — which overwrites the depth buffer across the entire `512x448` screen unless `rdApplyAfailWrites` (`afail == 1` or `3`) temporarily sets `rdDepthMask(false)`.

## 3. Notes
- Per task instructions, the game was not built, run, or committed.

STATUS: DONE
