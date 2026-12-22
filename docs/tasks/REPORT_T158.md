Task T158

## Summary
- **(A) Reverted all `FIX-T157` changes** across `render/rd_texture.cpp`, `render/rd_view.cpp`, and `gs/gs_frontend.cpp`, restoring single-latest `RdClutNote` per `RdClutKey`, the `{tex0, texa}` `RdTexKey` cache key, and direct `ps2xRdGetTextureForBatch` calls. Confirmed no `FIX-T157` text remains in the three files.
- **(B) Added `PROBE-T158` per-batch texture identity logging** to `logs/cs_batches.csv` for every drawn 3D batch in the default 3D draw loop when `PS2X_CSLOG=1` and `dof_matched > 0`, buffered in memory (capped at 4000 rows/frame) and flushed once per frame via `std::fwrite`.

## Functions & Symbols Touched
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp`:
  - Removed `rdClutPerDrawOn`, `RdStateSlot::clutHash`, `RdTexKey::clutHash`, `kClutHistoryCap`, `RdClutHistory`, `ps2xRdCurrentClutHash`, `ps2xRdGetTextureClut`, `ps2xRdNoteStateClut`, `ps2xRdLookupClut`.
  - Restored `g_clutNotes` to `std::unordered_map<RdClutKey, RdClutNote, RdClutKeyHash>`, `RdTexKeyHash` to `{tex0, texa}`, `ps2xRdNoteClut`, `probeLogMemBlock`, `rdDecodeAndHashTex`, `ps2xRdGetTexture`, `ps2xRdNoteState`, and `ps2xRdGetClutRgba256`.
  - Added `thread_local` `g_lastBoundContentHash` and `g_lastBoundTexFrameAge`, exposed via `ps2xRdLastBoundContentHash()` and `ps2xRdLastBoundTexFrameAge()`, updated across all return paths of `ps2xRdGetTexture` and `ps2xRdGetTextureForBatch`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - Removed `ps2xRdGetTextureClut`, `ps2xRdLookupClut`, and `rdGet3dBatchTexture`; restored `ps2xRdGetTextureForBatch` calls in both `stateCacheOn` and default 3D draw loops.
  - Added `extern` declarations for `ps2xRdLastBoundContentHash()` and `ps2xRdLastBoundTexFrameAge()`.
  - Added `CsBatchLogRow`, `s_csBatchRows`, `s_csBatchesFp`, per-batch row capture in the default 3D draw loop, and `logs/cs_batches.csv` header + per-frame `std::fwrite` flush in `csLogFrame`.
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - Removed `ps2xRdNoteStateClut` / `ps2xRdCurrentClutHash` extern declarations and the `ps2xRdNoteStateClut` call in `rdNoteKickBookkeeping`.

STATUS: DONE
