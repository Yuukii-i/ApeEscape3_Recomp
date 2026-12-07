Task T109
- render/rd_gfx_vk.cpp: removed leftover T104 holdBlackTexId overlay block from uploadPaletteTexture; endFrame already implements T108 holdCopyTexId presentation.
- ps2_runtime.cpp: added global-scope `extern float ps2xLevelHoldOverlayAlpha();` declaration before use at `::ps2xLevelHoldOverlayAlpha()`.
- Re-checked T108 changes in rd_scenery.cpp, rd_gfx_vk.cpp, ps2_runtime.cpp, ps2_spu2_audio.cpp, and rd_water_vk.inc against declarations and namespaces.
- Build/run: not executed (shell commands disabled per task instructions).
STATUS: DONE
