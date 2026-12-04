Task T98
Updated updateDynBuffer in PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp:
1. Switched buffer allocation to std::make_shared_for_overwrite<uint8_t[]>(sizeBytes) (C++20).
2. Restricted covered-write removal to the last 8 entries of each pending list using std::remove_if + erase, preserving order.
Not compiled/run (no shell commands permitted).
STATUS: DONE
