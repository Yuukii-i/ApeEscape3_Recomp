Task T157

## Summary
Implemented per-draw CLUT tracking and variant caching for `rd_texture` 3D draws (`// FIX-T157`), gated by `PS2X_RD_CLUTPERDRAW` (read once, default ON; `=0` disables).

## Functions Touched

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp`
- Added `rdClutPerDrawOn()` reading `PS2X_RD_CLUTPERDRAW` once (default ON, `0` disables).
- Added `clutHash` (`std::atomic<uint64_t>`) to `RdStateSlot`.
- Extended `RdTexKey` and `RdTexKeyHash` with `uint64_t clutHash` (default `0`).
- Replaced single `RdClutNote` in `g_clutNotes` with `RdClutHistory` (up to `kClutHistoryCap = 8` notes per `RdClutKey`, keyed by `clutHash`, tracking `latest` and `writePos`).
- `ps2xRdNoteClut`: inserts/updates note by `clutHash` in `RdClutHistory` (or slot 0 only if `PS2X_RD_CLUTPERDRAW=0`).
- Added `uint64_t ps2xRdCurrentClutHash(uint64_t tex0)`: returns `clutHash` of the latest note for `tex0`'s `RdClutKey`, or `0` if disabled / not indexed / absent.
- `probeLogMemBlock`: updated `cnBytes` calculation to use `sizeof(RdClutHistory)`.
- `rdDecodeAndHashTex`: added `uint64_t wantClutHash = 0ull`; selects the matching history note when `wantClutHash != 0`, falling back to `latest` if not in history.
- Added `uint32_t ps2xRdGetTextureClut(uint64_t tex0, uint64_t texa, uint64_t wantClutHash)` and made `ps2xRdGetTexture(tex0, texa)` delegate to `ps2xRdGetTextureClut(tex0, texa, 0ull)`.
- `ps2xRdNoteState`: clears `slot.clutHash` to `0` before publishing `slot.serial`.
- Added `void ps2xRdNoteStateClut(uint32_t serial, uint64_t clutHash)` and `bool ps2xRdLookupClut(uint32_t serial, uint64_t &clutHash)` (valid only if `slot.serial == serial` and `rdClutPerDrawOn()`).
- `ps2xRdGetClutRgba256`: updated to read `notes[latest]` from `RdClutHistory`.

### `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`
- Added `extern` declarations for `ps2xRdNoteStateClut` and `ps2xRdCurrentClutHash`.
- `rdNoteKickBookkeeping`: right after `ps2xRdNoteState(s_rdCurSerial, ..., packedTex0, ...)`, calls `ps2xRdNoteStateClut(s_rdCurSerial, ps2xRdCurrentClutHash(packedTex0))`.

### `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`
- Added `extern` declarations for `ps2xRdGetTextureClut` and `ps2xRdLookupClut`, and helper `rdGet3dBatchTexture`.
- Switched 3D call sites to `rdGet3dBatchTexture` (calls `ps2xRdGetTextureClut(tex0, texa, clutHash)` only when `gsOk`, ring `gsTex0` key == `batch.tex0` key, `ps2xRdLookupClut` succeeds, and `clutHash != 0`; otherwise falls back to `ps2xRdGetTextureForBatch(batch.kickSerial, tex0, texa)`).

## Call Sites Switched in `rd_view.cpp`
- Switched (3D):
  1. `stateCacheOn` (`FEAT-FG6`) 3D draw path (`texId = rdGet3dBatchTexture(...)`).
  2. Default non-state-cache 3D draw path (`const unsigned int texId = rdGet3dBatchTexture(...)`).
- Untouched (2D/UI):
  1. `emit2dBatch` (`ps2xRdGetTextureForBatch(b0.texSerial, b0.tex0, b0.texa)`).
  2. `resolve2dTexId` (`ps2xRdGetTextureForBatch(b.texSerial, b.tex0, b.texa)`).

## Memory Bounds
- `g_stateRing`: `kRdRingSize` = 524,288 (`1 << 19`) slots; adding `std::atomic<uint64_t> clutHash` adds 8 bytes/slot = 4 MiB fixed.
- `g_clutNotes`: bounded to 8 `RdClutNote` entries (~1,040 bytes each, ~8.3 KiB + 12 bytes metadata) per `RdClutKey` (replacing 1 `RdClutNote` per key).
- `g_texCache`: variants are keyed by `(tex0Key, texa, clutHash)` and bounded by the existing 600-frame eviction scan in `ps2xRdTexTickFrame()` (which counts and evicts all entries including variants).

## Verification
- Not built or run (per task instructions).

STATUS: DONE
