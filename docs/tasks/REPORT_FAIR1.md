Task FAIR1

Edited `PS2Recomp/ps2xRuntime/CMakeLists.txt` (lines 446-448, marked `# DEV-FAIR1`) right after the `ps2_runtime` library target definition to set per-source `COMPILE_OPTIONS` `"/GL-;/fp:precise"` on `src/lib/dev/lean_ab.cpp` under `if(MSVC)`.

No other files were modified and no terminal commands were run.

STATUS: DONE
