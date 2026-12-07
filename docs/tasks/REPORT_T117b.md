Task T117b
Removed unsupported SDL_GAMEPAD_TYPE_GAMECUBE case from GamepadTypeName in PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp.
Verified SDL_GamepadType and all T117 SDL calls/constants against build/_deps/sdl3-src/include/SDL3/SDL_gamepad.h (SDL 3.2.0), SDL_guid.h, and SDL_events.h.
Re-checked global-scope externs, signatures, and declarations across ps2x_config.cpp, ps2_sdl_platform.cpp, and ps2_debug_panel.cpp.
Compile not run (shell commands disabled by task).
STATUS: DONE
