Task T128b

## Summary of Changes

1. **Fixed use-before-declaration in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`**:
   - Moved the declarations of `g_rdPresentW` and `g_rdPresentH` (previously at lines 846-847, inside the anonymous namespace) up to lines 792-793, immediately above `drainRdOrderPendingLocked()`, which reads them at lines 823-824 (previously lines 821-822).
   - No headers were modified, and no behaviour was changed.

2. **Re-checked T127/T128 additions for use-before-declaration**:
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`: Checked `rdTvFxOn`, `rdTvLogOn`, `rdIsNonFullE00Batch`, `rdFindNonFullE00Batch`, `s_tvSnap*`, `drainRdOrderPendingLocked`, `ps2xRdPublish2D`, `ps2xRdDraw` (composition selection, widescreen/UV pass, `[tvsnap]` capture/release, `shouldDefer2d`, `draw2dUntil`, `emit2dBatch`). No other uses before declaration were found.
   - `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`: Checked `copyBackbufferToTexture` (`firstPassInFrame` layout check using `s_vk`, `ensureRenderPass`, `invalidateCommandBufferState`). All referenced symbols are declared earlier in the file.

## Unverified by Reading

- Not compiled or run in the game (per task rules).

STATUS: DONE
