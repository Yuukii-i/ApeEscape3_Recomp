Task T162b

Checked `logs/build_all_errors.txt`, which reported a single compile error:
- `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp(2447): error C3861: 't162RecordFbKick': identifier not found`

Root cause:
- `t162RecordFbKick` is called in `VU1Interpreter::finishXgkick()` (previously line 2447, now line 2449), while its `static` definition is at line 3610 (after `#include "vu1_func.inc"`).

Fix applied:
- Added a forward declaration `static void t162RecordFbKick(uint32_t verts, uint32_t gifBytes); // PROBE-T162` in `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp` at line 2424, right before `VU1Interpreter::finishXgkick()`.
- No headers were modified, and no build, run, or commit was executed.

STATUS: DONE
