Task T96
Removed the T86/T87 display-sync experiment across the four runtime files:
- platform/ps2_sdl_platform.cpp: removed DisplaySyncState, vblank thread, DXGI/DisplayConfig refresh query, phase fit, slot logic, ps2xSync* functions, PS2X_SYNC_DISPLAY, dxgi.h/dxgi.lib, mutex/thread includes, and unused ps2xRdInterpActive extern.
- ps2_runtime.cpp: removed g_ps2xSyncGuestVblankQpc and ps2xSync* externs, restored non-sync path in paceBeforeSwapSdl, removed sync fields from CadenceState and [cad] log, removed ps2xCadenceSyncHudGet.
- ps2_debug_panel.cpp: removed sync HUD fields and ps2xCadenceSyncHudGet; kept picRep/picSkip and ORDER ON/OFF.
- ps2_spu2_audio.cpp: removed PS2X_SPU2_GUESTCLOCK / isSpu2WallclockMode and FIX-T86 ring-fill drift block; left ps2xSpu2GuestVblank as a no-op stub.
Note: not compiled or grepped via shell (shell commands forbidden by task rules).
STATUS: DONE
