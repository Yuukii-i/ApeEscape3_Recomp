Task SD2

Updated `rd_scenery_decode.cpp` (`// FIX-SCN6`) so only models with at least one `0x25` material node whose NUL-terminated name (within 96 bytes, bounds-checked) ALL contain `"kage"` are classified as pure shadow overlays in `shadowModels`. Mixed models and non-`0x25` node names are treated as normal shadow-casting pieces.

## Changes
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp`:
  - `hasKageName`: scans NUL-terminated string up to 96 bytes (`std::min<size_t>(96u, size - namePtr)`).
  - `walkTree`: counts `typ == 0x25u` material nodes with valid `extra` pointers (`matCount`) and how many contain `"kage"` (`kageMatCount`); ignores names on other node types.
  - `rdSceneryDecode`: classifies a model as a shadow overlay only when `matCount > 0u && kageMatCount == matCount`.

## Checks
- `scenery_test.exe` (compiled into `%TEMP%\scenery_test.exe` since `build/` is read-only in sandbox) + `rd_scenery_decode.cpp` compiled cleanly with `cl /std:c++20 /O2 /W3`:
  - `logs/level/castle_a_pcsx2_ram.bin` -> `pieces=21 triangles=24634 shadowModels=0`
  - `logs/level/beach2_pcsx2_ram.bin` -> `pieces=33 triangles=18499 shadowModels=3`
  - `logs/ramdump_1.bin` -> `pieces=31 triangles=34092 shadowModels=1`
  - `--garbage` -> `garbage ok`

STATUS: DONE
