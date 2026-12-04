Task T76

Updated `tools/cookie3d/render_cookie.py` according to `docs/NEXT_TASK.md`:

- **Face design (`build_front_face_texture`)**:
  - Removed the outer rim groove circle (`sd_rim` at r=128) and its depth/colour contributions.
  - Moved the 28 border dots to ring radius 125.0 (was 111.0) with dot radius 11.0 (was 10.0), keeping count and angles unchanged.
  - Moved the middle circle groove to radius 107.0 (was 94.0); lettering, holes, and colour values unchanged.
  - Restricted toasted edge darkening to a very soft blend beyond r=132 (`smoothstep_np(132.0, 139.0, rr) * 0.28`).
- **Disc geometry (`build_disc_profile`, `create_disc_and_outline`)**:
  - Set `DISC_RIM_HALF = 14.0`, `DISC_FRONT_DOME = 28.0`, `DISC_FRONT_FLAT_R = 96.0`, `DISC_ROUND_EDGE_R = 10.0`, and `DISC_BACK_CORNER_R = 2.0`.
  - Replaced the front profile with a flat plateau for r <= 96 at z = rim_half + 28, a smooth convex quadratic curve from r = 96 outwards with zero slope at r = 96, and a C1 tangent-continuous circular round edge (`DISC_ROUND_EDGE_R = 10.0`) solved via `solve_front_dome_join()` into the equator at r = 139.
  - Increased front radial sampling to `radial_segs=96` and `rim_segs=24` with smooth normals, and kept planar-projected `Cookie_Front` across the full front curve to the equator so the edge dots are not clipped or stretched.
  - Kept the back flat at z = -14 (`y = DISC_RIM_HALF`).
- **Verification**:
  - Verified changes by code inspection; no shell/terminal commands were executed as required.

STATUS: DONE
