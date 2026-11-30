Task VF5b

## Changes
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp` (`// FEAT-BEAMSUN`):
  - Added `extern void ps2xSafeLog(const char *fmt, ...); // FEAT-BEAMSUN` at global (file) scope after the top-level includes (line 17).

## Checked FEAT-BEAMSUN Symbols Across All Files
- `ps2xSafeLog(const char *, ...)` (called in `ps2_debug_panel.cpp` and `rd_lamps.cpp`): declared at global scope in both files; defined in the linked runtime.
- `ps2xBeamDraftSetFromSun(bool)` (called in `ps2_debug_panel.cpp` and `rd_lamps.cpp`): declared in `render/rd_lamps.h`, defined in `render/rd_lamps.cpp`.
- `ps2xBeamDraftToggleFromSun()` (called in `ps2_sdl_platform.cpp`): declared in `render/rd_lamps.h`, defined in `render/rd_lamps.cpp`.
- `ps2xEnhanceSettings()` (called in `rd_lamps.cpp` and `ps2_debug_panel.cpp`): declared in `render/rd_enhance.h` (included in both files), defined in `render/rd_enhance_profile.cpp`.
- `rdBeamFromDraft(const RdBeamDraft &)` (called in `rd_lamps.cpp` and `rd_enhance_vk.inc`): `inline` in `render/rd_lamps.h`.
- `ps2xBeamDraftActive()`, `ps2xBeamDraftSet(...)`, `ps2xBeamDraftConfirm()`, `ps2xBeamDraftCancel()` (called in `ps2_sdl_platform.cpp`, `ps2_debug_panel.cpp`, `rd_enhance_vk.inc`): declared in `render/rd_lamps.h`, defined in `render/rd_lamps.cpp`.

## Verification
- Code review only (no build or game run per task instructions).

STATUS: DONE
