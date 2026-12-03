# Task T18: fix Dear ImGui "Missing PopID()" in the F1 panel (ps2_debug_panel.cpp)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T18.md, task id T18. Tiny task, one file.
In the F1 effects panel, the helper lambda `group(name)` calls ImGui::PushID(name) and returns CollapsingHeader. Every
`if (group("X")) { ... }` block MUST be followed by exactly one `ImGui::PopID();` right after its closing brace (see the older
groups, e.g. "Colour grading" ~line 2265-2275). Some groups added by T5, T9, T12, T13, T14 and T10 are missing it or have an
extra one, so ImGui reports "In window 'Runtime Debugger': Missing PopID()" three times each frame.
Fix: audit EVERY `group("...")` use in the file in order, and make push/pop balanced: one PopID after each group block, none
extra (e.g. two PopID in a row near line ~3528-3529, the second belongs to the previous group or is extra; a PopID near line
~2732 is also unpaired; the loop at ~2706-2711 has its own Push/Pop and is fine). Groups that currently look unpopped:
the one before "Weather" (~2970, time of day), "Weather", "Ground reaction", "Reflective ground" and possibly "Clouds".
Verify at the end by counting: number of `group("` calls equals number of group-closing `ImGui::PopID();`, and no early
`return`/`continue` inside a group block skips the pop. Do not change any UI behaviour otherwise.
