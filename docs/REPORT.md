Task SB3

Wrapped `rd_scenery_vk.inc` and its forward declarations in `rd_gfx_vk.cpp` in an anonymous namespace inside `rdgfx_vk` (`// FIX-SCN3`), matching `void sceneryDestroy()` at line 865.

## Edited Line Ranges
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_vk.inc`: lines 3 and 377 (`namespace { // FIX-SCN3` ... `} // namespace // FIX-SCN3`).
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`: lines 4112-4115 (wrapped `sceneryEnsureBuffers()` and `sceneryDrawLines(...)` in `namespace { // FIX-SCN3` ... `} // namespace // FIX-SCN3`).

## Verification
- Verified by reading `rd_gfx_vk.cpp` (lines 864-874, 4110-4120) and `rd_scenery_vk.inc` (lines 1-6, 370-377): all `scenery*` declarations and definitions are in `rdgfx_vk::<anonymous namespace>`. Build/run skipped per instructions.

STATUS: DONE
