Task T163

## Kick-finish point
- `PS2Recomp/ps2xRuntime/src/lib/vu/ps2_vu1_core.cpp:3895-3931` (inside `VU1Interpreter::execute`, `if (vncOk)` right after `vu1func::g_t162KicksFuncOk.fetch_add(1u, std::memory_order_relaxed)`).

## Flag & counter wiring
- **Declarations (`vu1_func.inc`, after `g_t162FbEvents`)**: Added `T163UntagReason` (`noRdActive`, `gifOffLt16`, `serial0`, `nohandler`), atomic counters `g_t163UntagTotal`, `g_t163UntagNoRdActive`, `g_t163UntagGifOffLt16`, `g_t163UntagSerial0`, `g_t163UntagNoHandler`, thread-local kick state (`t_t163HasKick`, `t_t163MarkCalled`, `t_t163Tagged`, `t_t163FailReason`, `t_t163Handler`, `t_t163Verts`, `t_t163GifBytes`, `t_t163RdActive`, `t_t163GifOff`, `t_t163Serial0`), and `g_t163UntagEvtMtx` / `g_t163UntagEvents` / `g_t163UntagPcCounts`.
- **Kick entry & `kick()` reset**:
  - `ps2_vu1_core.cpp` (`VU1Interpreter::execute`, `if (m_unit == Unit::VU1)`): resets all `t_t163*` thread-local flags before dispatch.
  - `vu1_func.inc` (`kick()`): sets `t_t163HasKick = true`, resets `t_t163MarkCalled = false`, `t_t163Tagged = false`, `t_t163FailReason = kT163_nohandler`, `t_t163Verts = 0u`, and records `t_t163GifBytes = total`.
- **Handler & vertex tracking (`vu1_func.inc`)**:
  - `vu1FuncRunInner` sets `t_t163Handler = static_cast<uint16_t>(h)` before the handler switch; `vu1FuncRun` sets `t_t163Handler = static_cast<uint16_t>(pc)` before `fxProgram0000`/`04A0`/`0A18`.
  - `recordClipPolygon`, `recordRigid`, `recordSkinned`, and `handler1EE0` (before `markGeometryKick`) record `t_t163Verts`.
- **`markGeometryKick()` (`vu1_func.inc`)**:
  - Sets `t_t163MarkCalled = true`. If `::ps2xRdActive() && gifOff >= 16u && t_scene.curKickSerial != 0u`, sets `t_t163Tagged = true` and tags bit `0x40000000u`. Otherwise increments `g_t163UntagNoRdActive`, `g_t163UntagGifOffLt16`, or `g_t163UntagSerial0` and records `t_t163FailReason`, `t_t163RdActive`, `t_t163GifOff`, and `t_t163Serial0`.
- **Kick-finish check (`ps2_vu1_core.cpp:3898-3931`)**:
  - When `t_t163HasKick` is true and `((curSer & 0x40000000u) != 0u) && t_t163Tagged` is false, increments `g_t163UntagTotal`. If `!t_t163MarkCalled`, increments `g_t163UntagNoHandler`. When `PS2X_CSLOG=1` (`t162CsLogOn()`), increments `g_t163UntagPcCounts[startPC & 0xFFFFu]` and pushes a `T163UntagEventRec` (capped at 512) to `g_t163UntagEvents`.
- **Stats readers (`ps2_vu1_core.cpp`)**: Added `ps2xVu1ReadT163Stats` and `ps2xVu1TakeT163UntagEvents` (returns up to 60 events and top 4 `mscal_pc:count` pairs sorted descending).

## Columns & files added (`rd_view.cpp`)
- **`logs/cs_frames.csv`**: Appended delta columns `untag_total,untag_noRdActive,untag_gifOffLt16,untag_serial0,untag_nohandler,untag_pcs` to the header and `csTailBuf` (`untag_pcs` formats up to 4 most frequent `0x%04x:%u` entries joined by `;`, or `none`).
- **`logs/cs_untag.csv`**: Opened alongside `logs/cs_vu1fb.csv` under `PS2X_CSLOG=1`; writes up to 60 rows per DoF frame (`dofDelta > 0`) with columns `csv_frame,serial,mscal_pc,handler,verts,gif_bytes,reason,rdActive,gifOff,serial0`.

STATUS: DONE
