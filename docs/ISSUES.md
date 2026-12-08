# Open issues

Playtest from the start, 2026-12-07 (plain graphics, aspect fill, 1080p). Screenshots are local only, in
`logs/playtest_1207/` (game-derived, never commit). Log: `logs/play_1207_2058_err.txt`.

| # | Issue (as reported) | Where | Shot | Status |
|---|---|---|---|---|
| 1 | Some 2D elements still assume 4:3: the edge of the 4:3 picture is visible | e.g. shop menu backdrop | 13 | shop fixed (T120, user confirmed); other screens as reported |
| 2 | Some transitions are still missing | various | | open |
| 3 | UI flickers a few times during transitions/animations before staying still | mostly level start | | open |
| 4 | In-engine cutscenes: UI broken (large black rectangles) | cutscenes | 9 | open |
| 5 | In-engine cutscenes: geometry flickers constantly | cutscenes | | open |
| 6 | In-engine cutscenes: very bad performance | cutscenes | | open |
| 7 | Boss cut-ins missing: only a black square that blinks away | boss intro | | open |
| 8 | Enemies still missing | castle | | open |
| 9 | Geometry missing unless the camera looks straight at it | castle and others | 10 vs 11 | open |
| 10 | Some objects or zones stop drawing further geometry | e.g. street level | 16 | open |
| 11 | One monkey has mesh explosions, reproducible: lasts while the game draws it, also off camera | castle | 12? | open |
| 12 | Car monkeys frozen in place, no reaction when hit | car area | 14, 15 | open |

To check (found while fixing 1, not reported): in widescreen the 2D layer is placed with square pixels
(scaleToShader = (h/448)*512/w), so a full 512x448 screen covers 8:7, narrower than the 4:3 a TV would show.
Compare a menu against PCSX2 before changing anything.

Menus stay 4:3 by design (user rule, 2026-11-26); backdrops, HUD, transitions and effects should be widescreen.

Notes [INFERRED]:
- 1 and 4: the black rectangles in shot 9 end at the same horizontal positions as the shop backdrop in shot 13,
  so they may share a cause. 7 may be related to 4.
- 9 and 10 may be the game culling against a 4:3 view (widening was never finished).
