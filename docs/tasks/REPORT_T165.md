Task T165

## Change Locations (`file:line`)

### `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
- `501-507`: Defined `g_t165SkipDofBuf` (`std::atomic<bool>`, default `false`, `PS2X_T165_SKIP=1` enables at startup) and declared `extern void ps2xRdRecordDofSkip(...)`.
- `539-545`: In `rdIsDofSkipBatch()`, when `g_t165SkipDofBuf` is ON, also return `true` for textured (`prim` bit 4 set, `psm == 0`) draws with `tbp0 >> 5` in `0x170..0x17f` (or `tbp0` in `{0x2e40, 0x2ea0, 0x2f40}`).
- `7262-7287`: At the `rdIsDofSkipBatch` skip site in `GS::queueDraw()`, when `PS2X_CSLOG=1` (`t164CsLogEnabled()`), compute screen-pixel bbox from `m_vtxQueue` minus `xyoffset` and call `ps2xRdRecordDofSkip(ps2xRdGetCsvFrame(), "gs_2d", ...)`.

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
- `597-626`: Added `CsDofSkipRow`, `s_csDofSkipMtx`, `s_csDofSkipRows`, `s_csDofSkipFp`, and `ps2xRdRecordDofSkip(...)` (capped at 200 rows/frame).
- `962`: Added `t165_skip,dofskip_rows` to `logs/cs_frames.csv` header.
- `1019-1025`: Opened `logs/cs_dofskip.csv` with header `frame,site,prim_hex,tex0_hex,fbp,alpha_hex,x0,y0,x1,y1,vcount,skipflag`.
- `1058-1061`: Cleared `s_csDofSkipRows` under `s_csDofSkipMtx` when `!s_fp`.
- `1475-1498`: Swapped `s_csDofSkipRows` under `s_csDofSkipMtx` and appended `t165_skip,dofskip_rows` to `csTailBuf`.
- `1569-1583`: Wrote `dofSkipRows` to `logs/cs_dofskip.csv` on DoF frames (`dofDelta > 0ull`).
- `1656`: Periodically flushed `s_csDofSkipFp`.
- `1676, 1702-1708`: Declared `extern std::atomic<bool> g_t165SkipDofBuf;` and updated `rdIsDofSkipBatch()` identically for `tbp0 >> 5` in `0x170..0x17f` (`{0x2e40, 0x2ea0, 0x2f40}`) when ON.
- `7863-7875`: At `draw2dUntil` `rdIsDofSkipBatch` skip site, recorded row with site `"rd_2d"` and `get2dBbox()` screen-pixel bbox (or `-1`).
- `9936-9948`: At `deferred2d` `rdIsDofSkipBatch` skip site, recorded row with site `"rd_def2d"` and `get2dBbox()` screen-pixel bbox (or `-1`).

### `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`
- `105`: Declared `extern std::atomic<bool> g_t165SkipDofBuf;`.
- `1881-1886`: Added `SDL_SCANCODE_F9` (`!ev.key.repeat`) handler to toggle `g_t165SkipDofBuf` live and log `[t165] skip=%d`.

## Key Used
- `F9` (`SDL_SCANCODE_F9`) toggles `g_t165SkipDofBuf` live and logs `[t165] skip=%d`.

## Columns Added
- `logs/cs_frames.csv`: `t165_skip`, `dofskip_rows`
- `logs/cs_dofskip.csv`: `frame,site,prim_hex,tex0_hex,fbp,alpha_hex,x0,y0,x1,y1,vcount,skipflag` (`site` values: `gs_2d`, `rd_2d`, `rd_def2d`)

STATUS: DONE