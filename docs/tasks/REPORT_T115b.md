Task T115b
- `rd_lamps.cpp`: added `static=0|1` load/save for `isStatic` in `emitters.ini` (defaults to 1).
- `rd_lamps.cpp`: implemented mutex-guarded remembered-emitter set (`ps2xEmittersRememberedGet`, `ps2xEmittersRememberedCount`, `ps2xEmittersRemember`, `ps2xEmittersForgetRemembered`, `ps2xEmittersShutdown`) with `mergeDist` dedup, 128 cap, sanitised `<stage>.emitted.ini` load/save, 10 s write throttle, and flush on stage change/shutdown.
- `ps2_debug_panel.cpp`: added `"remembered: N (this area)"`, `"Forget remembered (this area)"` button, and `"Static (remember position)"` checkbox in the Emitter pick group.
- `ps2_runtime.cpp`: called `ps2xEmittersShutdown()` at runtime shutdown alongside `ps2xSceneryShutdown()` and `ps2xBounceShutdown()`.
STATUS: DONE
