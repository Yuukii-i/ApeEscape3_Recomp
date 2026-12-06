Task T105
- PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp: replaced invalid settings.shadow.on with (settings.shadows.on && settings.shadows.strength > 0.0f) in needShadows, matching rd_enhance_vk.inc's sceneryUpdateSunMap condition.
- PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp: added forward declarations for createTexture2DInternal and drawTextureOverlay after RdVkState s_vk so endFrame()'s hold overlay compiles.
- Re-checked all 7 T104 files (rd_bounce.cpp, rd_water_vk.inc, rd_scenery.cpp, EeScheduler.cpp, ps2_runtime.cpp, rd_enhance_vk.inc, rd_gfx_vk.cpp): member names, signatures, includes, and namespaces match declarations.
- Note: no build was run (shell commands forbidden by task instructions).
STATUS: DONE