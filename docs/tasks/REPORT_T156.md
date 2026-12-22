Task T156

## Functions Touched
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp`:
  - `rdDecodeAndHashTex`: extracted shared CLUT-lookup/fallback, `decodeTextureRaw`, `decodeTexel`, and FNV-1a 64-bit `contentHash` computation from `ps2xRdGetTexture` so both cache decode and the GS probe use identical hashing without cache/stat side effects when `updateStats == false`.
  - `ps2xRdProbeTexContent`: new non-caching VRAM+CLUT content hash probe for a `(tex0, texa)` pair using `thread_local` scratch buffers.
  - `ps2xRdGetTexture`: added `PS2X_RD_TEXSTRICT=1` (`s_texStrict`, read once, default off) to bypass both the `lastFrame == curFrame` and `< 30` frame reuse shortcuts so every lookup re-hashes VRAM and only re-uploads when `contentHash != hash`.
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - `t156CsLogEnabled`, `t156RecordDraw`, `ps2xRdT156FinishFrame`, `ps2xRdTakeTexMultiProbe`: per-frame GS-side texture content change probe gated on `PS2X_CSLOG=1` and `g_ps2xOracleActive`, triggered in `GS::queueDraw` when `tex0Key` (`tex0 & (0x3FFFFFFFFull | (0xFFFFFFull << 37))`) or the combined upload/CLUT generation (`g_rdVramGen`, `g_rdClutGen`, `m_nativeImageUploadCount`) changes, capped at 2000 hash computations per frame, and finalized in `GS::latchHostPresentationFrame`.
  - `GS::queueDraw`, `GS::latchHostPresentationFrame`: wired `t156RecordDraw` and `ps2xRdT156FinishFrame`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - `csLogFrame`: appended `tex_keys,tex_multi,tex_multi_draws` as the last columns of `logs/cs_frames.csv` (header and rows) and added `logs/cs_texmulti.csv` (`csv_frame,tex0,first_hash,new_hash,serial`, max 12 rows per frame, DoF frames only).

## What the Hash Covers
`rdDecodeAndHashTex` (used by both `ps2xRdGetTexture` and `ps2xRdProbeTexContent`) computes a 64-bit FNV-1a hash (`fnv1a64`) over:
1. Texture geometry/format parameters (`params[0..7]`): `{tbp0, tbw, psm, tw, th, cbp, cpsm, csa}` (32 bytes).
2. `texa` (8 bytes).
3. The full decoded RGBA8888 pixel buffer (`w * h * 4` bytes) produced by `decodeTextureRaw` from `g_rdVram` + `decodeTexel`, including CLUT lookup for indexed formats (`isIndexedPsm(psm)`): either the noted GS CLUT from `g_clutNotes` (when present for `{tbp0, tbw, psm, tw, th}`) or the fallback CLUT read directly from `g_rdVram` at `cbp`/`cpsm`, with `applyTexa` applied.

STATUS: DONE
