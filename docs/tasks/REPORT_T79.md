Task T79

Implemented Task T79 in [render_cookie.py](file:///c:/ApeEscape3_Recomp/tools/cookie3d/render_cookie.py):

1. **Chunkier front profile**:
   - Updated `DISC_FRONT_BASE_H = 12.0` and `DISC_FRONT_CROWN_H = 13.0` so `front_profile_y(r)` implements `f(r) = 12 + 13 * (1 - (r/R)^4)` with `y = -f(r)` and preserves the C1 tangent-continuous front corner join (`solve_front_corner_join`).

2. **Subtle smooth back bulge**:
   - Replaced `DISC_BACK_Y` and the flat back cap with `DISC_BACK_BASE_H = 6.0`, `DISC_BACK_CROWN_H = 4.0`, and `back_profile_y(r)` implementing `g(r) = 6 + 4 * (1 - (r/R)^4)` with `y = +g(r)`.
   - Added `solve_back_corner_join()` (sharing `_solve_corner_join`) for a C1 tangent-continuous join between the back curve and the back rim arc.
   - Updated `build_disc_profile` and `create_disc_and_outline` to sample the back curve densely (`radial_segs=128`) with `smooth = True` on all back quads and the back cap triangles; the inverted-hull outline mesh follows the updated geometry.

3. **Real baked-biscuit texture (front, back, and rim)**:
   - Replaced the 48 uniform speckles with a shared numpy texture pipeline (`value_noise_2d`, `_stamp_crumbs`, `_stamp_pores`, `apply_biscuit_texture`) using fixed random seeds (`42` front, `1337` back, `777` rim):
     - Broad mottling (30-60 px, +-6% lightness, golden <-> orange-brown shift).
     - Medium mottling (8-16 px, +-7% lightness).
     - Sandy grain (1.5-2.5 px per-cell noise, +-9% lightness).
     - Irregular pale crumbs (`#FFE6B0` to `#FFF3D6`, radius 0.6-1.8 px, ~350 on faces) and brown crumbs (`#A8641F` to `#7E4512`, radius 0.6-1.6 px, ~300 on faces) with varied opacity `0.4-0.9`.
     - ~25 tiny pores (radius 1.2-2.0 px, dark dot with light lower edge).
     - Uneven rim toasting modulated by broad noise (no clean ring).
   - Attenuated texture strength to 50% on carved floors (`1.0 - 0.5 * carved_mask`) and added subtle grain height (`0.030 * grain + 0.025 * medium`) to `depth` before `np.gradient` bevel shading.
   - Added `build_rim_texture` (horizontally seamless `3584x64` `CookieRimTex`), assigned rim UVs in `create_disc_and_outline`, and updated `make_side_material` to multiply `CookieRimTex` with the toon-shaded rim ramp.

4. **Verification**:
   - Not executed in Blender because shell/terminal commands are disabled in this run.

STATUS: DONE
