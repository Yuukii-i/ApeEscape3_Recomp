# Task T25: one compile error in the T21 ocean code
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T25.md, task id T25. Tiny task.
Build error: rd_water_vk.inc(1217): error C3861: 'oceanStopWorker': identifier not found. The function is defined at line ~1554
but called at line ~1217 earlier in the same file (inside waterDestroy or similar), so it needs a forward declaration before its
first use, in the same (anonymous) namespace scope as the definition: `void oceanStopWorker();`. Add it near the top of the
water code (or just above the first caller). Keep it inside the same anonymous namespace as the definition so the linker finds
it (the T17 namespace lesson). Then scan the T21 code for any other function used before it is defined or declared in a different
namespace than its definition (e.g. oceanStartWorker, publish/upload helpers) and fix those too.
