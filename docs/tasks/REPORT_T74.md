Task T74

Updated `tools/cookie3d/render_cookie.py` (shape only; no colour, texture, or lettering changes):

- Replaced the near-flat disc constants with the domed-lens parameters (`DISC_RADIUS = 139.0`, `DISC_DOME_R = 131.0`, `DISC_RIM_HALF = 13.0`, `DISC_FRONT_DOME = 30.0`, `DISC_FRONT_EXP = 2.4`, `DISC_BACK_DOME = 14.0`, `DISC_BACK_EXP = 2.0`, `OUTLINE_OFFSET = 9.0`).
- Rewrote `build_disc_profile()` to generate a smooth lathed profile:
  - Front dome: `y = -(DISC_RIM_HALF + 30 * (1 - (r / DISC_DOME_R)^2.4))` over `64` radial steps.
  - Back dome: `y = +(DISC_RIM_HALF + 14 * (1 - (r / DISC_DOME_R)^2.0))` over `64` radial steps.
  - Round rim edge: two C1-tangent-matched cubic Bezier arcs (`12` segments each) joining `(DISC_DOME_R, -DISC_RIM_HALF)` -> `(DISC_RADIUS, 0)` -> `(DISC_DOME_R, +DISC_RIM_HALF)` with vertical tangent at the equator and no crease or flat cylindrical band.
- Updated `create_disc_and_outline()` to use `angular_segs = 256` (>= 192) and `radial_segs = 64` (>= 64), assign `front_mat` / `side_mat` / `back_mat` per profile band (`quad_mats`) rather than a `y_mid` threshold, and preserve the 9 px inverted-hull outline on the smooth convex normals.
- Added per-frame alpha bounding box reporting in `main()` after each rendered PNG is written.
- Note: Blender could not be executed in this headless session because shell/terminal commands are disabled.

STATUS: DONE
