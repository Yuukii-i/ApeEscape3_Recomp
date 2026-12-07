Task T2

## Files and changes
- [rd_lamps.h](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h): Added `RdLampAnim` (`kLampAnimSteady`..`kLampAnimStrobe`) and per-lamp fields `anim`, `animSpeed`, `animAmount`, `animSeed`, and `color2[3]` (defaulting to steady).
- [rd_lamps.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.cpp): Updated `lampEqual`, `ps2xLampsAddAt` (assigns distinct `animSeed` per lamp), `*.lights.ini` loader (older 8-, 11-, and 19-value `lamp=` lines default to `kLampAnimSteady`), and `ps2xLampsSave`.
- [rd_enhance_vk.inc](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc): Computed per-frame CPU animation multiplier and color shift from real time (`fxTime` via `steady_clock`, active in pause and free-cam) for Candle flicker, Broken lamp, Pulse, Magic shimmer (`color` ↔ `color2`), and Strobe; applied to `u.lampColor[i]` and cone-lamp `FEAT-BEAM` emission.
- [ps2_debug_panel.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp): Added `Anim` combo (`Steady`, `Candle flicker`, `Broken lamp`, `Pulse`, `Magic shimmer`, `Strobe`), `Anim speed`, `Anim amount`, `Anim seed`, and `Color 2` (for Magic shimmer) in `group("Lamps")`.

## How to test in game
1. Open F1 -> Graphics -> Lamps, select or add a lamp (even while paused or in free-cam).
2. Change the `Anim` combo to `Candle flicker`, `Broken lamp`, `Pulse`, `Magic shimmer`, or `Strobe` and verify live preview runs continuously.
3. Adjust `Anim speed`, `Anim amount`, `Anim seed` (and `Color 2` for Magic shimmer), and enable `Show beam` on a Cone lamp to verify the beam animates with the lamp.
4. Click `Save lamps` and reload the level; verify `*.lights.ini` restores the animation settings and older `*.lights.ini` files load as `Steady`.

## Settings names
- Per-lamp fields in `*.lights.ini` (`lamp=`): `anim`, `animSpeed`, `animAmount`, `animSeed`, `color2` (no new `SETTING_FIELD` globals).

## Not done
- Not compiled or run in-game (per `COMMON.md`).

STATUS: DONE
