Task T18

Summary:
Audited every `group("...")` call and `ImGui::PushID` / `ImGui::PopID` pair in `ps2_debug_panel.cpp`, fixing 4 missing `ImGui::PopID();` calls and 1 extra `ImGui::PopID();` call so every `group(...)` block is balanced 1:1.

Changes (`PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`):
- Added missing `ImGui::PopID();` after `"Time of day"` group.
- Added missing `ImGui::PopID();` after `"Weather"` group.
- Added missing `ImGui::PopID();` after `"Ground reaction"` group.
- Added missing `ImGui::PopID();` after `"Reflective ground"` group.
- Removed the duplicate `ImGui::PopID();` after `"Clones"` group.

Verification:
- Counted `group("...")` blocks vs group-closing `ImGui::PopID();` calls: `29` `group(...)` blocks and `29` group-closing `ImGui::PopID();` calls (`30` total `ImGui::PopID()` including the 1 inner loop `PushID`/`PopID` in `"Grass"`).
- Verified zero early `return` or `continue` statements skip a `PopID()` inside any `group(...)` block.

STATUS: DONE
