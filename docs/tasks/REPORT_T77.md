Task T77

Updated `tools/cookie3d/render_cookie.py` with the following changes:

1. **Shape (`build_disc_profile`, `front_profile_y`, `solve_front_corner_join`, `create_disc_and_outline`)**:
   - Replaced the flat-plateau + quadratic-dome constants (`DISC_RIM_HALF`, `DISC_FRONT_DOME`, `DISC_FRONT_FLAT_R`, `DISC_ROUND_EDGE_R`) and `solve_front_dome_join()` with a single smooth quartic front profile `f(r) = 10 + 12 * (1 - (r/R)^4)` (`y = -f(r)`, centre `y = -22`, rim `y = -10`).
   - Kept the back completely flat at `y = +6` (`DISC_BACK_Y = 6.0`; total thickness 28 at centre, ~16 near rim; edge-on outline width ~46 px, height ~298 px).
   - Sampled the front curve densely (`radial_segs = 128`) from `r = 0` with smooth shading on both the front cap triangles and all front quads for continuous normals.
   - Added C1 tangent-continuous rounded rim corners (`DISC_FRONT_CORNER_R = 7.0`, `DISC_BACK_CORNER_R = 5.0`) joined by a smooth vertical transition (`wall_segs = 6`, `smooth = True`), with the inverted-hull outline (`OUTLINE_OFFSET = 9.0`) following the same profile.

2. **Seamless Rim / No Visible Band (`make_side_material`)**:
   - Replaced `make_toon_material` on `Cookie_Side` with `make_side_material`, which blends smoothly (`SMOOTHSTEP` on `Object.Y`) from the front face edge colour (`#D69646`) at `y_front_end` into the 3-stop toon-shaded rim and into the back face edge colour (`#8C4D1D`) at `y = +6.0`.

3. **Colour Fix & Pixel Printout (`pixels_to_blender_image`, `main`)**:
   - **Cause of washed-out colour**: `pixels_to_blender_image` previously converted sRGB texture arrays with `srgb_to_linear_np`, stored them in a `float_buffer=True` image marked `"Non-Color"`, and called `img.pack()` before feeding `ShaderNodeTexImage -> ShaderNodeEmission`. Marking the packed image `"Non-Color"` bypassed Blender's sRGB-to-linear input transform while packing/sampling the float buffer, desaturating and greying the warm biscuit tones (`#F8CB74` / `#EDB058`) under `Standard` view transform.
   - **Fix**: Updated `pixels_to_blender_image` to store the sRGB `[0, 1]` values directly in a standard sRGB image (`float_buffer=False`, `img.colorspace_settings.name = "sRGB"`) and removed the unused `srgb_to_linear_np` helper.
   - Added a printout in `main()` after rendering `frame_front.png` for pixels `(160, 120)` and `(160, 185)` in top-left origin (`h - 1 - py`).
   - Note: Blender was not executed because shell/terminal commands are disabled in this headless run.

STATUS: DONE
