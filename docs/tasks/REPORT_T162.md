Task T162

## Dispatch Condition (Functional vs Fallback VU1 Path)
In `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp` (`VU1Interpreter::execute`), a VU1 program kick (`m_unit == Unit::VU1`) is dispatched to the functional engine (`vu1func::vu1FuncExec`) only when ALL of the following hold:
1. `s_vu1FuncCfgOk`: `vu1func::funcOn()` (`PS2X_VU1_FUNC != 0`), `!s_vuAnyProbe` (`PS2X_PROBE_VU3D`, `probe_ae::isEnabled()`, `isDcProbeEnabled()`, `isMovieHleVerify()` all off), `(vu1VerifyMode() & 1) == 0`, `!rpOn()`, `!capOn()`, `!svOn()`.
2. `!s_vfyRef && !s_kickRec && memory != nullptr`.
3. `codeSize == 16384u && dataSize == 16384u`.
4. `startPC & 0xFFFFu` is one of `0x0008`, `0x0040`, `0x0000`, `0x04A0`, `0x0A18`.
5. `vuCode == memory->getVU1Code()`.
6. `vu1func::imageSelect(s_hcCurHash, vuCode)` returns `true` (microcode image matches `kHandlerSigs[0]` or `fxProgram` bit 63 in `s_imgCache`).
7. `vu1func::vu1FuncExec(...)` returns `true`.

## Path Taken by Fallback Kicks
When the dispatch condition fails or `vu1FuncExec` returns `false` (rolling back `vuData` via `UndoLog` and clearing `kicks`/`gif`), `VU1Interpreter::execute` flushes any batched PATH1 packets (`flushPath1Pending`) and falls through to:
1. `probe_ae::handleMovieHleMscal(...)` (if movie HLE microcode matches, handles it and returns).
2. `VU1Interpreter::run(...)`, which executes the program via `vu1NativeRun` (when `vuNativeOn` is true) or the VU1 pair interpreter loop, and submits any XGKICK GIF packets via `VU1Interpreter::finishXgkick()` -> `memory->submitGifPacket(GifPathId::Path1, ...)` without `0x7F` NOP kick-serial tags or `markGeometryKick` (`0x40000000`) 3D scene recording. Consequently, those draws are absent from the 3D scene list and are replayed by the `rd_view.cpp` 2D path.

## Fallback / Bail-out Reasons (`T162FbReason` in `vu/vu1_func.inc`)
- **Dispatch gate (`ps2_vu1_core.cpp`, `VU1Interpreter::execute`)**:
  - `cfg_off`: `!s_vu1FuncCfgOk`
  - `vfy_ref`: `s_vfyRef`
  - `kick_rec`: `s_kickRec`
  - `no_mem`: `memory == nullptr`
  - `bad_size`: `codeSize != 16384u || dataSize != 16384u`
  - `not_vu1code`: `vuCode != memory->getVU1Code()`
  - `bad_pc`: `startPC & 0xFFFFu` not in `{0x0008, 0x0040, 0x0000, 0x04A0, 0x0A18}` (also `vu1FuncRun` `0xF001`)
  - `bad_img`: `!vu1func::imageSelect(s_hcCurHash, vuCode)`
- **`vu1FuncExec` / `vu1FuncRun` (`vu/vu1_func.inc`)**:
  - `bad_dsize`: `dataSize != 16384u` (`0xF002`)
  - `fx_0000`, `fx_04a0`, `fx_0a18`: `fxProgram0000`/`04A0`/`0A18` returned `false` (count > 4096 or `kick` failed)
  - `memo_skip`: `PS2X_VU1_FUNC_MEMO` streak >= 4 skip (`0xF040`)
- **`vu1FuncRunInner` (`vu/vu1_func.inc`)**:
  - `img_handler_off`: handler signature bit in `imgMask` is 0 (`0x4000 | h`)
  - `kick_fmt3`: `kick()` saw GIF tag `FLG == 3` (`0xF010`, via `0050`/`0088`/clip)
  - `kick_len`: `kick()` saw unaligned or `> 64KB` GIF packet (`0xF011`)
  - `c80_range`: `0x0C80` copy loop `count == 0 || count > 1024` (`0xF020`)
  - `1ee0_rigidN`, `1ee0_skinN`, `1ee0_alias13`, `1ee0_gather`, `1ee0_div0`, `1ee0_skick`, `1ee0_rclip`, `1ee0_rkick`, `1ee0_ckick`: `fb1EE0` reasons in `handler1EE0` / `rigid2440` / `clipPolygon`
  - `new_off`: `!funcNewOn` (`PS2X_VU1_FUNC_NEW=0`) for new handlers
  - `h_00a8`, `h_0af0`, `h_0b40`, `h_15e0`, `h_1900`, `h_1c48`, `h_3160`, `h_0840`, `h_0cc0`, `h_1090`, `h_02e0`, `h_0628`, `h_0640`, `h_1720`, `h_1a68`, `h_0198`, `h_01c8`, `h_0b38`, `h_1910`, `h_1cd8`, `h_32a0`, `h_0560`, `h_0ae0`, `h_0c38`, `h_1cc0`, `h_1e50`, `h_2e20`, `h_2e88`: individual handler bail-outs
  - `unk_handler`: `default:` in `vu1FuncRunInner` switch
  - `step_budget`: `vu1FuncRunInner` hit 100000-step limit (`0xF030`)

## Files Edited
- `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc`
- `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp`
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`

STATUS: DONE
