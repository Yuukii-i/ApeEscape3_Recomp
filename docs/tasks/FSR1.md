# FSR1: camera motion vectors and single-sample depth for frame generation, with a debug view. Do NOT
build/run/commit. Root c:\ApeEscape3_Recomp\PS2Recomp\ps2xRuntime. Mark `// FEAT-FG1`. No edits to existing .h
except our own src/lib/render/rd_enhance.h. Logs with ps2xSafeLog only.
Read: render/rd_enhance_vk.inc (post stage, world reconstruction, debug views), shaders/fx_debug.frag.

1. A setting "frame generation inputs": env PS2X_FG_INPUTS=1 (later tasks switch it on themselves). Declare
   `bool ps2xEnhanceFgInputsOn(); void ps2xEnhanceSetFgInputs(bool);` in rd_enhance.h.
2. When it is on and a valid camera exists, the post stage (which must then run even if Enhanced is off, without
   changing the picture) renders two images at render resolution, single sample, SAMPLED+STORAGE+TRANSFER usage:
   motion R16G16_SFLOAT and depth R32_SFLOAT (depth = the scene depth, sample 0 when multisampled).
   Motion convention (FidelityFX / Streamline "previous minus current", in pixels of the render target):
   for each pixel reconstruct world position from depth as fx_debug does, project with the PREVIOUS frame's
   clip-from-world (and previous viewport), motion = previousPixel - currentPixel. Sky / cleared depth: use a
   very far point along the view ray so that camera rotation still gives motion. If there is no previous matrix,
   or it is identical to the current one, motion is zero. Keep the previous matrix once per presented world frame
   (not per redraw of the same frame: when the same composition is drawn again, motion must be zero).
3. PS2X_ENH_DEBUG=motion (view 3; add to the panel combo): colour = 0.5 + motion/32 in R,G, B=0.5.
4. Provide `bool ps2xEnhanceFgImages(...)` in rd_enhance.h returning the two VkImage/VkImageView handles, size,
   layouts and a "valid this frame" flag (declare with void* or VkImage via vulkan_core.h), for the next task.
5. Log once per second when on: `[fg] inputs frames=<n> cameraMoved=<n>`.
Reply in <=8 lines (files, conventions, anything unsure).
