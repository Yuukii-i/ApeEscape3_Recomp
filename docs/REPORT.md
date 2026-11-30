Task SEL1b

## Fix
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_grass.cpp`: Changed `g_areaBladesMap` (line 81) from `std::unordered_map<size_t, uint32_t>` to `std::unordered_map<uint32_t, uint32_t>` so `g_areaBladesMap = std::move(areaCounts)` (line 499) and `g_areaBladesMap.find(static_cast<uint32_t>(strokeIndex))` (line 510) use the same `uint32_t` key type.

## Containers Checked
Checked all other `FEAT-AREA` containers across `PS2Recomp/ps2xRuntime/src/lib/render/` (`*.h`, `*.cpp`, `*.inc`):
- `g_areaPts` (`std::vector<float>` in `rd_lamps.cpp`), `RdGrassStroke::areaPts` (`std::vector<float>` in `rd_lamps.h`), `RdLampSnapshot::areaPts` (`std::vector<float>` in `rd_lamps.h`), and `fillPts` (`std::vector<float>` in `rd_enhance_vk.inc`): consistent `std::vector<float>` types on all moves/copies.
- `gridXZ` (`std::vector<std::pair<float, float>>` in `rd_enhance_vk.inc`) and `newPuffs` (`std::vector<RdPuff>` in `rd_enhance_vk.inc` / `rd_lamps.cpp`): consistent element and parameter types.

## Verification
Static inspection of `rd_grass.cpp` and `FEAT-AREA` containers completed. Build and runtime were not executed per task instructions.

STATUS: DONE
