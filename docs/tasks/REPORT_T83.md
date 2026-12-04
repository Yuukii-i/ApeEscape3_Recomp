Task T83

Implemented Task T83 across:
- `tools/cookie3d/render_cookie.py`:
  - Added optional `pale_crumb_hexes` and `brown_crumb_hexes` keyword parameters to `apply_biscuit_texture` (preserving identical defaults for the front face and rim).
  - Updated `build_back_face_texture` to produce a darker baked underside (`#A06635` base, `#8A4E22` toasted toward the rim, brown-toned mottling/grain/specks, no letters/dots/holes) and a soft-edged ~11 px light golden lip ring (`#E0A458`, highlights `#F2C478`) at the outer edge of the back face.
  - Left front face, rim, geometry, outline, lighting, and camera untouched.
- `tools/cookie3d/render_sheet.py`:
  - Implemented 16-frame spin rendering (`r1c1`..`r6c1`) with rotation sign verification, bisection yaw solving on projected mesh+outline bounds, monotonicity checks, horizontal centring on cell `x=160`, per-frame `spin_r{r}c{c}.png` output, and alpha-bbox / border / target-width logging and warnings.
  - Implemented the numpy anti-aliased `r6c2` empty-slot marker (disc radius 122, `(27,27,27)` alpha 94; white `(252,252,252)` alpha 220 dashed ring, radius 128, 10 px thick, 14 dashes, duty 0.66, rounded dash ends starting at 25 deg clockwise from `+x`).
  - Implemented clipped straight-alpha compositing of `frame_broken1.png`, `frame_broken2.png`, and `frame_broken3.png` at `(643,1612)`, `(-1,1935)`, and `(320,1935)`, keeping `x >= 960` and `r7c3` transparent, and saving `refs/ui_redraw/cookies.png` as straight-alpha RGBA.

Note: No shell or terminal commands were run (per headless mode constraints), so `blender -b -noaudio -P tools/cookie3d/render_sheet.py` was not executed in this session.

STATUS: DONE
