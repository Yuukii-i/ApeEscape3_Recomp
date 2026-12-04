# Task T22: make reflective ground (T14) actually work + a reusable "pick ground under the mouse" tool
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T22.md, task id T22.
User test of T14: enabling reflective ground changes nothing, and the gloss brush "does not activate". Puddles/rain (T23, T24)
depend on this, so make it solid. Files: shaders/fx_effects.frag (ref block, uRef0/uRef1, uGlossMap), rd_enhance_vk.inc (gloss
texture, ref uniforms, brush), rd_enhance.h, rd_enhance_profile.cpp, ps2_debug_panel.cpp ("Reflective ground" group).
1. Find why there is no visible effect. Likely causes to check one by one: gloss map defaults to 0 everywhere (so strength 0 until
   painted), ref.on not copied into the uniform, uniform offsets/static_assert mismatch with the shader block, the up-facing test
   rejecting everything (normal from depth wrong sign/space), reflection result multiplied away, binding 26 not bound in the MSAA
   variant (fx_effects_ms), or the pass skipped when no zone file exists. Fix every cause you find.
2. Add `ref.base` (0..1, default 0.0) = gloss used everywhere regardless of the mask (mask adds on top), so enabling works at once;
   add `ref.test` checkbox that forces gloss 1 everywhere (to verify the SSR) and a debug view 12 that must show the final gloss.
3. SSR quality for ground: march in view space with thickness test, binary refine, fade at screen edges, sky fallback, jitter by
   blue noise + 1 step temporal blur so it is smooth at 8-16 steps; roughness blur by mip bias of the scene colour.
4. Mouse ground pick (shared tool): function in rd_enhance_vk.inc (+ declaration in rd_enhance.h) `bool ps2xPickGround(float outXYZ[3])`
   that reads the depth at the mouse position (ImGui mouse pos mapped to the render viewport; use the depth buffer copy or the
   linear depth the DoF/focus pass has, read back with a 1 pixel copy, a frame late is fine) and reconstructs the world position.
   Works in normal game camera AND free camera. Expose the result so other tools can draw a ring gizmo at it.
5. Gloss brush rewrite: F1 button "Paint gloss mode" (toggle, visible state). While on: the ground pick position is the brush centre,
   a circle gizmo is drawn on the ground (overlay quad or debug lines already used for lamps), LMB paints, RMB erases, mouse wheel
   changes the radius, unless the mouse is over an ImGui window. Radius/strength/hardness sliders. Save for zone writes <zone>.gloss.
