Task T128

## Summary of Changes

All changes are gated by `PS2X_RD_TVFX` (`rdTvFxOn()`, default on; `PS2X_RD_TVFX=0` preserves old behaviour) and build on the uncommitted T127 changes in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` (plus one targeted fix in `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`, no headers modified, no build or game run performed):

1. **TV Composition Retention & Queue Protection**:
   - Extracted `rdIsNonFullE00Batch` from `rdFindNonFullE00Batch` in `rd_view.cpp`.
   - In `ps2xRdDraw`, when `rdTvFxOn()` is enabled and the selected composition (`chosen2d`) has a textured `tbp0 == 0xE00`, `psm == 0` non-full-screen batch (`isTvComp`), both `rejectPartial` and `wantKeepPrev` are bypassed so pure-2D TV power-off compositions are never dropped in favour of the previous 3D frame.
   - In `ps2xRdPublish2D` (`g_rdOrderPendingQueue`), `drainRdOrderPendingLocked` (`g_rdOrderQueue`), and `ps2xRdDraw` (`g_rdOrderQueue.size() > 2u`), consecutive TV compositions are protected from queue-cap eviction (up to a 32-entry safety bound in the pending/order queues).

2. **Snapshot Capture, Freeze, and Release (`[tvsnap]`)**:
   - In `rd_gfx_vk.cpp` (`copyBackbufferToTexture`), when `s_vk.firstPassInFrame` is true, `ensureRenderPass(true, ...)` is now only called if `curLayout == VK_IMAGE_LAYOUT_UNDEFINED`. Because `s_vk.colorImage` / `s_vk.resolveImage` persists across frames and ImGui overlays are drawn onto `swapImage` in `endFrame()`, the previous presented scene (without overlays/debug UI) remains accessible in `srcImage` at the start of `ps2xRdDraw`.
   - **Per-frame cost when no TV composition exists**: zero GPU copies and zero extra passes in Vulkan (only a scan of `local2dBatches` checking `prim`/`tex0` and vertex bounds when `rdTvFxOn()` is enabled).
   - In `ps2xRdDraw` (before `clearScreenBuffers` / any drawing), on the first TV composition of a run (`!s_tvSnapFilled`), `rdgfx::copyBackbufferToTexture` copies `[vx, vy, vw, vh]` into `s_tvSnapTexId` (`s_tvSnapW` x `s_tvSnapH`) and logs `[tvsnap] capture size=... texId=...`. While TV compositions continue, `s_tvSnapFilled` stays true and the snapshot is frozen. After 10 `ps2xRdDraw` calls without a TV composition (`s_tvSnapMissCount >= 10u`), or on `g_rdNeedGpuReset`, the texture is freed and `[tvsnap] release size=... texId=...` is logged. Does not depend on `PS2X_RD_FBTEX`.

3. **TV Batch Drawing, UV Mapping, and Widescreen Positioning**:
   - Inside `if (hasNew2d)` in `rd_view.cpp`:
     - When `g_rdAspectK > 1.0f`, non-full `tbp0 == 0xE00` `psm == 0` batches skip 4:3 HUD re-anchoring (`continue;`) so `x` in `0..fbW` covers the full window and `y` is unchanged; if `b.scissor != 0ull`, its X range is widened to `0..fbW-1` so `applyScissor` does not clip the full-window quad.
     - Before `uploadRdVbo`, vertex UVs of those batches are scaled by `(texW / fbW, texH / fbH)` (where `texW`/`texH` come from `tex0` `tw`/`th`, i.e., `512x512` for `tw=9, th=9`) to map the `fbW x fbH` screen region to `[0, 1] x [0, 1]` of the snapshot.
   - In `draw2dUntil` / `emit2dBatch`:
     - Non-full TV batches are exempted from `skip-fbFeedback` (and `shouldDefer2d` / merge breaks) when `s_tvSnapFilled && s_tvSnapTexId != 0u`, bound to `s_tvSnapTexId` with `palMode = 0` and `tccVal = 0` so opaque vertex/batch colour is used without `FEAT-RD9` cleared-alpha interference.

4. **Black Background Verification**:
   - The T127 `FEAT-RD36` tail-clear check preserves the black clear before the TV quad; `shouldDefer2d` returns `false` for TV batches so `PS2X_RD_2DLATE=1` cannot reorder the quad before a tail clear; `isRdCopyBufSkip` only matches `>= 0.80 * vpW * vpH`; and `applyScissor` is widened to full-width in widescreen.

## Unverified by Reading

- Not compiled or run in the game (per task rules).
- Non-Vulkan (OpenGL/raylib) backend behaviour at `ps2xRdDraw` entry was not tested; if the GL default backbuffer is invalidated/cleared by `SwapBuffers` or overlays before `ps2xRdDraw`, `copyBackbufferToTexture` on the first TV frame would capture whatever is currently in the GL read framebuffer.

STATUS: DONE
