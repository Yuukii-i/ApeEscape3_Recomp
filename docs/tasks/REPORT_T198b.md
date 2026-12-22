Task T198b

Implemented `FIX-T198b` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp` only (no headers, no CMake, no build/run/commit):

1. Updated `skipDofTex` at line 7823 from `rdDofNativeOn() && (dofType == 3u)` to `rdDofNativeOn() && (dofType == 2u)` (`// FIX-T198b`) so it matches the `rdClassifyDofBatch` composite flag (`2u`) rather than `kDofComposite` (`3u`).
2. Modified files:
   - `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
   - `docs/REPORT.md`

STATUS: DONE
