Task T168

## Summary (`// PROBE-T168`, `.cpp`/`.inc` only, no headers, gated on `PS2X_CSLOG=1`)

### 1. Path ID Tracking (`t_t168Path`)
- Path IDs (`1`=Path1, `2`=Path2, `3`=Path3, `0`=unknown) are stored in `static thread_local uint8_t t_t168Path` in `PS2Recomp/ps2xRuntime/src/lib/gs/ps2_gif_arbiter.cpp:24` and exported via `extern "C" uint8_t ps2xT168GetPath()` and `extern "C" void ps2xT168SetPath(uint8_t p)` at `ps2_gif_arbiter.cpp:25-26` (no headers modified).
- RAII guards set and restore `t_t168Path` at each GIF submit entry point:
  - `PS2Recomp/ps2xRuntime/src/lib/gs/ps2_gif_arbiter.cpp:27-32` (`T168PathGuard`) and `ps2_gif_arbiter.cpp:635` inside `GifArbiter::drain()` around `m_processFn(...)` using `static_cast<uint8_t>(pkt.pathId)`.
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp:20-31` (`T168MemPathGuard`), used in:
    - `PS2Memory::flushMaskedPath3Packets` (`ps2_memory.cpp:4270`, Path3 = `3u`)
    - `PS2Memory::submitGifPacket` (`ps2_memory.cpp:4296`, `static_cast<uint8_t>(pathId)`)
    - `PS2Memory::tryProcessNativeGifImageUploadChain` (`ps2_memory.cpp:4648`, Path3 = `3u` around `gs.uploadImageNative`)
    - `PS2Memory::tryProcessNativeGifPackedChain` (`ps2_memory.cpp:4731`, Path3 = `3u` around `gs.processNativePackedGIFPacket`)
  - `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc:24-41` (`T168Vu1PathGuard`), used in `vu1FuncExec` (`vu1_func.inc:6761,6780`) around direct `gs.processGIFPacket(...)` calls when `memory == nullptr` (Path1 = `1u`).

### 2. Serial Setter, Reset/Overwrite, and `ser0` Triangle Probes
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - `#include <mutex>` and `#include <thread>` at `gs_frontend.cpp:25-26`.
  - Probe state, `t168CsLogEnabled()` (`PS2X_CSLOG=1` cached), `t168CurTidHash()`, `t168NoteSerialWrite()`, `ps2xRdReadT168Stats()`, and `ps2xRdTakeT168ResetEvents()` at `gs_frontend.cpp:157-247`.
  - `t168NoteSerialWrite` called at all `s_rdCurSerial` write/reset sites:
    - `forceClassic` OFF reset (`gs_frontend.cpp:3246`)
    - `forceClassic` ON reset (`gs_frontend.cpp:3316`)
    - `GS::processGIFPacket` GIF tag EOP reset (`tagEop=1`, `gs_frontend.cpp:5504`)
    - `GS::processNativePackedGIFPacket` GIF tag EOP reset (`tagEop=1`, `gs_frontend.cpp:5550`)
    - Register `0x7f` write when `ps2xRdActive()` (`gs_frontend.cpp:6389-6397`, also updates `s_t168SetterTid` and `s_t168SetterPath`)
    - Register `0x7f` reset when `!ps2xRdActive()` (`gs_frontend.cpp:6403`)
  - 2D push site (`s_rdCurSerial == 0u`, `gs_frontend.cpp:7337-7348`): counts `g_t168Ser0P1`, `g_t168Ser0P2`, `g_t168Ser0P3`, `g_t168Ser0Unk` by `ps2xT168GetPath()` for triangle primitives (`GS_PRIM_TRIANGLE`, `GS_PRIM_TRISTRIP`, `GS_PRIM_TRIFAN`) with `batch.vertexCount == 3u`.

### 3. Split Kicks Counter
- `PS2Recomp/ps2xRuntime/src/lib/vu/vu1_func.inc:27,6893-6897`: `g_t168SplitKicks` and `ps2xVu1ReadT168SplitKicks()` (note: `vu1FuncExec` submits each kick in a single call, either coalesced or one call per kick).

### 4. CSV Logging (`cs_frames.csv` and `logs/cs_t168.csv`)
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - `extern` declarations and `s_csT168Fp` at `rd_view.cpp:958-966`.
  - `csLogFrame`:
    - Per-frame delta state `s_prevT168*` at `rd_view.cpp:1001-1008`.
    - Appended columns to `logs/cs_frames.csv` (`rd_view.cpp:1019`): `t168_reset_total,t168_reset_xthread,t168_reset_xpath,t168_ser0_p1,t168_ser0_p2,t168_ser0_p3,t168_ser0_unk,t168_split_kicks`, formatted into `csTailBuf` at `rd_view.cpp:1546-1584`.
    - Opened `logs/cs_t168.csv` (`rd_view.cpp:1084-1089`) with header `frame,kind,old_serial_hex,new_serial_hex,setter_tid,cur_tid,setter_path,cur_path,tag_eop`, drained events in the `!s_fp` branch (`rd_view.cpp:1140-1143`), wrote up to 25 rows per DoF frame (`rd_view.cpp:1735-1754`), and flushed `s_csT168Fp` (`rd_view.cpp:1772`).

Note: No shell/terminal commands, builds, or runs were executed per instructions.

STATUS: DONE