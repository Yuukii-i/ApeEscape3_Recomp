Task T113
Implemented explicit editor tool modes (0=None default, 1=Lamps, 2=Fog, 3=Grass, 4=Beam, 5=Emitter pick).
- rd_lamps.cpp: added global g_rdActiveTool (default 0) + ps2xToolGet/ps2xToolSet; synced Mist/Grass/Beam/EmitPick toggles.
- rd_gfx_vk.cpp & rd_enhance_vk.inc: declared ::ps2xToolGet() at global scope; gated lamp preview & FEAT-PICK click/drag on Lamps tool (1), brushes on (2)/(3), draft on (4); None (0) and Emitter pick (5) do nothing in FEAT-PICK.
- ps2_debug_panel.cpp: added "Tool" button row with active highlight and one-line click hint at top of Enhance tools; routed Emitter pick checkbox and click through ps2xToolGet/ps2xToolSet.
- Headers: rd_enhance.h and rd_lamps.h were NOT modified (avoided via global extern declarations).
- Build/runtime tests: not run (shell commands forbidden by task instructions).
STATUS: DONE
