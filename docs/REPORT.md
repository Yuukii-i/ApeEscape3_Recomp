Task T48

Summary:
Fixed the broken T46 clipmap ring geometry so every level (0..8) uses the same half-width `H` cells (`32 / 40 / 48` per quality) with `s0 = 96.0 / H`, inner hole `h = H/2 - 2` on levels `>= 1` (2-cell overlap margin covering max snap offset `<= s_L`), downward depth bias `-0.02 * lvl` on coarser levels so finer levels win the depth test without z-fighting, and uniform `kOuter = H` geomorphing in `water_mesh.vert`.

Cause:
In T46, level 0 used `K0 = 2 * KR` while ring levels `>= 1` used half-width `KR` with hole `KR - 2`, so level 1 had the same outer extent as level 0 (`2 * KR * s0`) and every ring only drew a 2-cell border strip, leaving gaps between levels.

Changes:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc` (`// FEAT-T48`):
  - Rebuilt all 9 clipmap levels (`0..8`) with half-width `H = {32, 40, 48}` (`W = 2H + 1`), `L0` full `[-H, +H]^2`, `L >= 1` ring minus `[-h, +h)^2` with `h = H/2 - 2`.
  - Set `kClipS0 = 96.0f / H` (`{3.0, 2.4, 2.0}`) and `kClipKRing = H` (`{32, 40, 48}`) in `su.waterParam13[2..3]`.
  - Totals for `H = 40` (Medium): `9 * 81^2 = 59,049` vertices in VBO (`<= 70k`), `49,249` vertices referenced (`6,561 + 8 * 5,336`), `154,944` indices (`VK_INDEX_TYPE_UINT32`).
- `PS2Recomp/ps2xRuntime/shaders/water_mesh.vert` (`// FEAT-T48`):
  - Removed the `2.0 * kRing` special case so `kOuter = max(uWaterParam13.w, 16.0)` (`H`) for all levels, geomorphing in `[0.75 * H, H - 2]`.
  - Added `-0.02 * lvl` downward Y bias on coarser levels so finer levels always win the depth test cleanly.

Hand-Verified Coverage Table for `H = 40` (`s0 = 2.4`, `h = 18`):
| Level | Cell Size `s_L` | Inner Hole (`[-h, +h]`) | Outer Extent (`[-H, +H]`) |
|---|---|---|---|
| 0 | 2.4 | none | +-96.0 |
| 1 | 4.8 | +-86.4 | +-192.0 |
| 2 | 9.6 | +-172.8 | +-384.0 |
| 3 | 19.2 | +-345.6 | +-768.0 |
| 4 | 38.4 | +-691.2 | +-1536.0 |
| 5 | 76.8 | +-1382.4 | +-3072.0 |
| 6 | 153.6 | +-2764.8 | +-6144.0 |
| 7 | 307.2 | +-5529.6 | +-12288.0 |
| 8 | 614.4 | +-11059.2 | +-24576.0 |

Verification:
- Validated `water_mesh.vert` and `water_surf.frag` with `glslangValidator.exe --target-env vulkan1.2 -V -l`: exited with code 0, zero errors/warnings.
- Did not build or run the game per task constraints.

STATUS: DONE
