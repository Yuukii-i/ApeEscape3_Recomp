Task T80
Updated `tools/cookie3d/render_cookie.py` to replace the front corner + straight side wall + back corner rim with one continuous smooth bullnose rim:
- Added `DISC_RIM_DEPTH = 12.0` (`r_join = DISC_RADIUS - 12.0 = 127.0 > 0.85 * DISC_RADIUS`), leaving `front_profile_y` and `back_profile_y` untouched for `r <= 0.85 R`.
- Replaced `_solve_corner_join`, `solve_front_corner_join`, and `solve_back_corner_join` with `front_profile_dy_dr`, `back_profile_dy_dr`, `rim_join_bounds`, and `_eval_cubic_bezier`.
- Updated `build_disc_profile` (default `rim_segs=40`, `20` segments on each half of the bullnose, all smooth shaded) to trace two $G^2$-joined cubic Bezier quarter-ellipse-like arcs from `(r_join, y_front)` through `(DISC_RADIUS, y_mid)` to `(r_join, y_back)`, tangent-continuous with both `front_profile_y` and `back_profile_y`.
- Updated `create_disc_and_outline` to use `rim_segs=40` and derive the inverted-hull outline directly from the same smooth profile, and updated `main()` to pass `(y_mid, y_back_join)` from `rim_join_bounds()` into `build_rim_texture` and `create_disc_and_outline` so the rim material blend and grain follow the new curve smoothly without covering the front-face dot ring.
- Note: Blender render was not executed because shell/terminal commands are disallowed in headless mode.
STATUS: DONE
