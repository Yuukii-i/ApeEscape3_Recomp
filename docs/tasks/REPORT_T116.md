Task T116
File: PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp (no header changes).
- Renamed F1 window to "Settings" and removed the Registers menu bar.
- Replaced tabs with: Display, Controllers, Graphics tools, Debug.
- Display: non-editor graphics/display settings; Controllers: old PAD view + placeholder line.
- Graphics tools: tool row, save buttons, and all enhancement editors grouped under Lights & darkness, Sky & atmosphere, Water, Grass & ground, Post effects, and collapsed Experimental (broken or untested); emitter click-in-view remains outside its group.
- Debug: sub tab bar with Game status (stage name, FPS, Threads), Disc files, and Logs.
- Deleted CPU, Kernel, IOP/SIF, RPC History, GS, DMA/IO, Memory tabs and unused helpers/state; Perf HUD and brush hint overlays unchanged.
- Not built (shell commands forbidden by task instructions).
STATUS: DONE
