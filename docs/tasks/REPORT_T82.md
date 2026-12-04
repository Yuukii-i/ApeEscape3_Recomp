Task T82

Updated `tools/cookie3d/render_broken.py` to render broken-biscuit frames 1, 2, and 3 in one headless Blender run using the approved frame 1 pipeline.

Changes made in `tools/cookie3d/render_broken.py`:
- Replaced the single `TRACES_PATH` / `OUT_PATH` / `PIECE_ORDER` constants with a `FrameConfig` dataclass and `FRAMES` table mapping frames 1, 2, and 3 to their traces files (`broken_f1_traces.txt`, `broken_f2_traces.txt`, `broken_f3_traces.txt`), output paths (`frame_broken1.png`, `frame_broken2.png`, `frame_broken3.png`), sheet centres, piece draw orders (`("E", "C", "A", "B", "D")`, `("B", "A", "C")`, `("A",)`), and `force_zero_pieces` (`{"D"}` for frame 1, empty for frames 2 and 3).
- Updated `load_traces()` to require and parse each file's own `centre at sheet point (cx,cy)` header and per-entry `origin=(ox,oy)` at runtime without falling back to frame 1's centre.
- Updated `fit_piece_displacement()` to accept `force_zero: bool = False` instead of hardcoding `name == "D"`, preserving the `MAX_DISP_PX = 45.0` rejection and warning.
- Added `parse_selected_frames()` to support optional frame selection args after `--` (e.g. `-- 2 3`), defaulting to all frames `[1, 2, 3]`.
- Extracted `render_frame()` to reseed `random.Random(2026)` at the start of each frame, build and render only that frame's pieces and crumbs, log per-frame piece/crumb counts, each piece's `d` and vertex count, saved path, and alpha bbox (with border-contact warning), and remove all per-frame objects and meshes in a `finally` block so nothing leaks between frames.
- Updated `main()` to build shared scene setup, textures, materials, and `CookieDisc` template (`hide_render = True`) once, then render all selected frames.

Verification:
- Not run (headless mode prohibits shell/terminal commands); ready for `blender -b -noaudio -P tools/cookie3d/render_broken.py`.

STATUS: DONE
