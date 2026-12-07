Task T73

## Changes Made
- Edited [tools/cookie3d/render_cookie.py](file:///C:/ApeEscape3_Recomp/tools/cookie3d/render_cookie.py):
  1. **Carved front and back face textures (no raised geometry)**:
     - Removed all raised face geometry (`create_balls`, `create_cloud_ring`, `create_holes`, `create_lettering`, `create_speckles`, `create_back_rim`, `add_tube_to_bmesh`, and the old node-based `make_front_face_material`).
     - Added `build_front_face_texture()` and `build_back_face_texture()` using `numpy` at 4x resolution (`1120x1120`, covering `[-140, +140]` face pixels) from signed distances:
       - Middle border: plain circle groove at `r = 94`, width `5`.
       - Outer rim groove: circle at `r = 128`, width `4`.
       - 28 border dots: flat round stamps (`r = 10`) on ring `r = 111` at `k * 360 / 28`, shallow (`0.36`, 45% of letter depth `0.80`), floor `#DE9C42`.
       - 8 holes (`r = 5.5` at `HOLE_COORDS_PX`), deepest (`1.00`), floor `#945016`.
       - Lettering (`LETTERING_SVG_PATH` with `-2.0 + 1.08 * x`, `-3.0 + 1.08 * y`), groove width `7` with round ends, depth `0.80`, floor `#A45E1C`.
       - Groove floors `#C57E32`, soft bevel walls (`~2 px` blur via `smoothstep_np` + two `box_blur_2d` passes), depth-gradient lighting from upper-left (`#FFDA92` lit lower-right inner wall, `#7C4010` shadowed upper-left inner wall), fine speckles inside `r = 88`, and toasted darkening (`#9C5418`) outside `r = 122`.
       - Back face texture with darker brown base (`#C07D3A` -> `#AA682C` -> `#7A3E14`), rim groove, 12 carved pits, and speckles.
     - Added `make_planar_texture_material()` to map both textures planar along object `X`/`Z` onto `ShaderNodeEmission` (`Strength = 1.0`).
  2. **Washed-out colours**:
     - **Cause**: `configure_render()` did not explicitly set `display_device = "sRGB"`, `exposure = 0.0`, and `gamma = 1.0`; `ball_mat` used near-white `#FFF2C4`; and `make_front_face_material()` drove the entire flat face through `WorldNormal dot LIGHT_DIR` (a constant `~0.8345` across the flat cap), preventing `#F8CB74` centre -> `#EDB058` flat-face variation and leaving the face looking uniformly pale/beige under non-default view/gamma settings.
     - **Fix**: Explicitly set `display_device = "sRGB"`, `view_transform = "Standard"`, `look = "None"`, `exposure = 0.0`, and `gamma = 1.0` in `configure_render()`; baked the `#F8CB74` (centre) to `#EDB058` (flat face) gradient into `build_front_face_texture()`, converting sRGB to linear once (`srgb_to_linear_np`) into a 32-bit float `Non-Color` `bpy.data.images` buffer so `ShaderNodeTexImage` -> `ShaderNodeEmission` performs no double sRGB conversion.
  3. **Domed lens edge shape & 9 px outline**:
     - Updated constants to `DISC_RADIUS = 137.0`, `DISC_THICKNESS = 57.0`, `DISC_SHOULDER_R = 130.0`, `DISC_DOME = 4.0`, `OUTLINE_OFFSET = 9.0`.
     - Replaced the flat-sided cylinder bevel in `build_disc_profile()` with a smooth domed face (`y = -28.5` at centre to `-24.5` at `r = 130`) and cubic Bezier rounded side to `(137.0, 0.0)`, mirrored for the back, giving a smooth tall narrow oval silhouette (`~75 x 292` px incl. 9 px `#2C241C` outline) at `yaw = 90` and preserving `~292` (front), `~250` (`yaw = 45`), and `~181` (`yaw = 66`).
     - Updated `create_disc_and_outline()` material split to `y_mid = ±20.0` so the `r = 128` outer rim groove stays on the front face material and the rounded side uses smooth `Cookie_Side` (`#8E4A12` / `#C97C2C` / `#EFAE52`).

## Verification
- Shell/terminal commands were not executed (disallowed in headless mode); script was not run against Blender in this session.

STATUS: DONE