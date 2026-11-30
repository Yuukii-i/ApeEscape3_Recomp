Task VF1c

## Changes
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp` (`// FEAT-VOLFOG`):
  - Moved the entire `"Volumetric fog"` group (`if (group("Volumetric fog")) { ... } ImGui::PopID();`) from after `if (changed) ps2xEnhanceSetSettings(s);` (formerly between `Lamps` and `Beams`) to just before `if (changed) ps2xEnhanceSetSettings(s);`, after the preceding group's `ImGui::PopID()`.
  - Verified `ImGui::PushID` (inside `group`) and `ImGui::PopID` pairing remains balanced at both locations.
  - Verified no other controls in `drawEnhanceProfileControls()` after `if (changed)` (`Lamps` and `Beams`) modify `s` or `changed` (they edit lamp/beam state directly via `ps2xLamps*` / `ps2xBeams*` / `ps2xBeamDraft*`).

## Verification
- Code review only (no build or game run per task instructions).

STATUS: DONE
