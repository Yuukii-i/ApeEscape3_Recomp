# FSR2: FSR frame generation (FidelityFX SDK 1.1.4, Vulkan). Do NOT build/run/commit. Mark `// FEAT-FSR2`.
Root c:\ApeEscape3_Recomp\PS2Recomp\ps2xRuntime. No edits to existing .h except our own render/rd_enhance.h.
Logs with ps2xSafeLog. SDK (read headers/docs there, do not modify): c:\ApeEscape3_Recomp\external\fsr\sdk
(ffx-api/include/ffx_api/{ffx_api.h,ffx_api_loader.h,ffx_framegeneration.h,vk/ffx_api_vk.h},
docs/techniques/frame-interpolation-swap-chain.md, PrebuiltSignedDLL/amd_fidelityfx_vk.dll). Older parked
"FEAT-FG*" interpolation code exists in the renderer: do not reuse or change it.

1. CMake: if c:/ApeEscape3_Recomp/external/fsr/sdk exists (cache var PS2X_FFX_SDK, default that path relative to
   the repo), add its include dir, define PS2X_HAS_FFX, and copy amd_fidelityfx_vk.dll next to ps2EntryRunner.
   Load the DLL at runtime with ffx_api_loader.h (no .lib). Without SDK or DLL everything builds and runs as now.
2. Setting `graphics.framegen` = off|fsr (env PS2X_FRAMEGEN, default off), in the F1 panel Graphics tab (combo,
   saved to ps2x.ini). Changing it may require a restart; say so in the panel.
3. Only when framegen=fsr at startup (platform/ps2_sdl_platform.cpp): create the extra queues the frame generation
   swapchain needs (async compute, present, image acquire; the RTX has 16 graphics queues in family 0, but select
   properly and fall back to "off" with a log if unavailable), enable required device features (timeline
   semaphores etc.), create the FFX frame generation swapchain context and use its replacement functions for
   create/destroy/get images/acquire/present everywhere our swapchain is used (including resize and shutdown).
4. Per presented world frame: create/keep the frame generation context (displaySize = swapchain, maxRenderSize =
   render target), call prepare with depth + motion vectors from the FSR1 stage (ps2xEnhanceFgImages; switch the
   inputs on), jitter 0, motionVectorScale per the FSR1 pixel convention, camera near/far/vertical fov derived
   from the camera matrices (document the derivation; use sane constants if uncertain), frame time delta,
   increasing frameID, reset=true after discontinuities (no previous matrix, stage change, resize).
   HUD: give the swapchain the HUD-less colour (the colour right before the HUD is drawn, copied at the same
   point) via HUDLessColor so UI is not distorted.
5. Disable generation (configure frameGenerationEnabled=false) when there is no valid world frame (menus, movies,
   loading, the same composition redrawn).
6. Log once: `[fsr] enabled queues=... ` or the reason it is off; once per second `[fsr] real=<n> generated=<n>`
   (use the FFX present count query).
Safety first: with framegen off nothing may change. Reply in <=10 lines: files, assumptions, risks, what is not
done.
