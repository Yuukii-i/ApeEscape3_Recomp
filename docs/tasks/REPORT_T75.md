Task T75

Edited `tools/cookie3d/render_cookie.py` (shape only; colours, texture design, lettering, camera, and 4 frames left unchanged):
- Added `DISC_FRONT_FLAT_R = 98.0`, `DISC_FRONT_BLEND_W = 4.0`, `DISC_BACK_CORNER_R = 5.0`, and `front_disc_y(r)` so the front centre circle (`r <= 98.0`) is flat at `front_disc_y(0.0)` and transitions smoothly (C1 over `4.0` px) into the existing domed fall-off for `r > 98.0`.
- Updated `build_disc_profile` and `create_disc_and_outline` to include a vertex loop at the `r = 98.0` plateau edge and flat-shaded normals (`smooth = False`) on the flat front plateau (`r <= 98.0`) and flat back disc.
- Replaced the back dome (`DISC_BACK_DOME`, `DISC_BACK_EXP`) with a flat back disc at `y = DISC_RIM_HALF` (`13.0`), joined to the `r = 139.0` rim by a vertical wall and a `5.0` px radius quarter-circle rounded corner.
- Verification: not run (shell/terminal commands disabled in headless mode).

STATUS: DONE
