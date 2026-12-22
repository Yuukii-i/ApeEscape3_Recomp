Task T153d

## Summary
Extended the T153 oracle to capture and compare per-triangle GS/RD render state (`tex0`, `alpha`, `test`, `zbuf`, `clamp`, `prim`) and raised the per-frame RD oracle triangle comparison cap from 6000 to 40000. All changes are marked `// PROBE-T153d` and remain active only when `PS2X_RD_ORACLE=1`, `PS2X_CSLOG=1`, and the DoF gate (`g_ps2xOracleActive`) are active.

## Files & Functions Touched
- `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:
  - `OracleTri`: added `fbp` (`uint32_t`), `alpha` (`uint64_t`), `test` (`uint64_t`), `zbuf` (`uint64_t`), `clamp` (`uint64_t`), `prim` (`uint64_t`) with identical layout to `rd_view.cpp`. Kept `kOracleRingCap = 262144u` (~30 MiB, ~8 frames at 32000 tris/frame).
  - `rdOracleRecordDraw`: populates `tri.fbp`, `tri.tex0`, `tri.alpha`, `tri.test`, `tri.zbuf`, `tri.clamp`, and `tri.prim` from the classic GS context and primitive register at draw time.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
  - `OracleTri`: matched identical struct layout.
  - `csScanBatchTris`: extended signature to accept `alpha`, `test`, `zbuf`, `clamp`, `prim`, `frame`; populates `OracleTri` state fields only when `rdOracleGateActive()` is true. Updated all 3 call sites in the 3D draw loop (merged state-cache path, unmerged state-cache path, non-state-cache path).
  - `orcWriteRow`: added `gsState` and `rdState` string columns appended at the end of every row (empty for non-`state` kinds).
  - `csLogFrame`:
    - Raised `kMaxOrcRdCmp` from `6000u` to `40000u` (preserving `capped` row if exceeded).
    - Appended `orc_tex0_diff,orc_alpha_diff,orc_test_diff,orc_zbuf_diff,orc_clamp_diff,orc_prim_diff` to `logs/cs_frames.csv`.
    - Appended `gs_state,rd_state` to `logs/cs_oracle.csv` header and emits `state` rows (up to 40 total rows per frame), preferring one sample per distinct `(field, gsval, rdval)` combination before any duplicate combinations.

## State Field Comparison & Masks
- `tex0`: masked on both sides with `0x3FFFFFFFFull | (0xFFFFFFull << 37)` (ignoring `TCC` bit 34, `TFX` bits 35..36, and `CLD` bits 61..63); compared when either triangle has `TME` set (`((rt.prim | gt.prim) & (1ull << 4)) != 0ull`).
- `alpha`: full 64-bit `ctx.alpha` vs `alpha` (`0xFFFFFFFFFFFFFFFFull`).
- `test`: full 64-bit `ctx.test` vs `test` (`0xFFFFFFFFFFFFFFFFull`).
- `zbuf`: full 64-bit `rdPackZbuf(ctx.zbuf)` vs `zbuf` (`0xFFFFFFFFFFFFFFFFull`).
- `clamp`: full 64-bit `ctx.clamp` vs `clamp` (`0xFFFFFFFFFFFFFFFFull`).
- `prim`: masked on both sides with `(1ull << 4) | (1ull << 6)` (`0x50ull`, `TME` and `ABE` bits).
- `fbp`: stored as `frame & 0x1FFu` in `OracleTri::fbp`.

## Verification
Per task instructions, no game run, shell commands, or build were executed. Verified changes by inspecting the edited regions in both source files.

STATUS: DONE
