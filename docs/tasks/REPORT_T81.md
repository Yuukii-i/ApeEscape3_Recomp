Task T81

Implemented `tools/cookie3d/render_broken.py` to render `refs/cookie3d/frame_broken1.png` from the 3D cookie mesh and `refs/cookie3d/broken_f1_traces.txt` without modifying `tools/cookie3d/render_cookie.py` (which already guards `main()` with `if __name__ == "__main__":`).

## Summary of Implementation
- **Trace loading & coordinate mapping (`load_traces`, `parse_svg_mlz_path`, `cell_to_world_xz`)**: Reads `[pieces]` (`A`–`E`) and `[crumbs]` from `refs/cookie3d/broken_f1_traces.txt` at runtime and converts sheet coordinates to 320x320 cell pixels and Blender world `(x, z)` coordinates.
- **Rim circle fitting (`fit_piece_displacement`, `_gauss_newton_circle_centre`)**: Fits a fixed-radius `139.0` circle centre to outer-rim vertices for pieces `A`, `B`, `C`, `E` via 2-point candidate scoring + Gauss-Newton least squares (`d = centre - (160, 160)`), uses `d = (0, 0)` for `D`, and rejects fits with `|d| > 45` px with a warning.
- **Ragged break surfaces & Boolean cutting (`roughen_break_polygon`, `create_cutter_prism`, `build_piece_object`)**: Densifies non-rim edges (~3 px spacing) with seeded perpendicular jitter (`±1.5` px), extrudes a closed manifold prism along Y, intersects `CookieDisc` using the `EXACT` Boolean solver (erroring on empty results), moves each piece back by `+d`, and applies a seeded `2–6°` X/Z tilt.
- **Materials (`make_interior_material`, `make_crumb_golden_material`)**: Added a procedural 3D `Cookie_Interior` material (`#F3CE8A` sandy base, `#FFEBC0` pale specks, `#B9772E` brown specks, darker toward `+Y` back face, toon-shaded) and `Cookie_Crumb_Golden` for crumb front faces.
- **Crumbs (`build_crumb_object`)**: Builds `10–16` px thick bevelled, jittered chunks at traced positions (`d = 0`) with random tilt up to `20°`.
- **Per-object rendering, AA outline dilation, and compositing (`render_object_rgba`, `dilate_alpha_aa`, `composite_over_pm`, `save_rgba_png`)**: Renders each piece (`E, C, A, B, D`) and crumb separately on transparent background, dilates alpha with an anti-aliased circular kernel (`9` px for pieces, `5` px for crumbs) in `#2C241C`, composites outline then colour in premultiplied alpha, writes `refs/cookie3d/frame_broken1.png`, and warns if alpha touches the 320x320 border.

## Verification
- Static implementation completed using file tools only (headless mode prohibits shell/terminal execution, so `blender -b -P tools/cookie3d/render_broken.py` was not executed in this session).

STATUS: DONE
