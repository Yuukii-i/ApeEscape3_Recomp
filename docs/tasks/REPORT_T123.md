Task T123

## Change Made
- Edited `recomp_source/sub_005EB374_0x5eb374.cpp` at the single line after `// 0x5eb5bc: <word>  c.lt.s      $f0, $f20` (line 543):
  - Replaced `FPU_C_OLT_S(ctx->f[0], ctx->f[20])` with an inline PS2-semantics raw-bit less-than lambda (using `std::memcpy`, `uint32_t`, `int64_t`), treating `(bits & 0x7F800000u) == 0u` as `0`, mapping magnitude to `-(int64_t)(bits & 0x7FFFFFFFu)` when the sign bit is set and `+(int64_t)(bits & 0x7FFFFFFFu)` otherwise, and comparing `key(ba) < key(bb)`.
  - Preserved the `ctx->fcr31` bit `0x800000` set/clear expression and marked the line `// PROBE-T123`.
  - No other lines or files in `recomp_source` or headers were modified.

## FPU Compare Macros in `PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h` (lines 1113-1128)
All 16 COP1 compare macros use host `float` comparisons / `isnan` (which treat `0x7FFFFFFF` as NaN):
- `FPU_C_F_S(a, b)`: `(0)`
- `FPU_C_UN_S(a, b)`: `(isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_EQ_S(a, b)`: `((float)(a) == (float)(b))`
- `FPU_C_UEQ_S(a, b)`: `((float)(a) == (float)(b) || isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_OLT_S(a, b)`: `((float)(a) < (float)(b))`
- `FPU_C_ULT_S(a, b)`: `((float)(a) < (float)(b) || isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_OLE_S(a, b)`: `((float)(a) <= (float)(b))`
- `FPU_C_ULE_S(a, b)`: `((float)(a) <= (float)(b) || isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_SF_S(a, b)`: `(0)`
- `FPU_C_NGLE_S(a, b)`: `(isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_SEQ_S(a, b)`: `((float)(a) == (float)(b))`
- `FPU_C_NGL_S(a, b)`: `((float)(a) == (float)(b) || isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_LT_S(a, b)`: `((float)(a) < (float)(b))`
- `FPU_C_NGE_S(a, b)`: `((float)(a) < (float)(b) || isnan((float)(a)) || isnan((float)(b)))`
- `FPU_C_LE_S(a, b)`: `((float)(a) <= (float)(b))`
- `FPU_C_NGT_S(a, b)`: `((float)(a) <= (float)(b) || isnan((float)(a)) || isnan((float)(b)))`

Note: `FPU_C_EQ_S`, `FPU_C_OLT_S`, `FPU_C_LT_S`, `FPU_C_OLE_S`, `FPU_C_LE_S`, `FPU_C_SEQ_S` all evaluate to `false` when either operand is `0x7FFFFFFF` (host NaN), whereas the unordered/negated variants (`FPU_C_UN_S`, `FPU_C_UEQ_S`, `FPU_C_ULT_S`, `FPU_C_ULE_S`, `FPU_C_NGLE_S`, `FPU_C_NGL_S`, `FPU_C_NGE_S`, `FPU_C_NGT_S`) evaluate to `true` via `isnan(...)` even when `0x7FFFFFFF` is an ordinary large PS2 float.

## Min / Max / Sqrt FPU Macros and `0x7FFFFFFF`
- Min/Max: No `FPU_MIN_S` or `FPU_MAX_S` macros exist in `ps2_runtime_macros.h` (only integer MMI `PS2_PMINW`/`PS2_PMAXW`/`PS2_PMINH`/`PS2_PMAXH`).
- Sqrt (COP1):
  - `FPU_SQRT_S(a)` -> `ps2_fsqrt((float)(a))`: checks `ps2_fall_normal` and falls back to `ps2_fsqrt_slow`, which uses `ps2_to_double`/`ps2_from_double` and handles `0x7FFFFFFF` properly.
  - `FPU_RSQRT_S(a, b)` -> `ps2_frsqrt((float)(a), (float)(b))`: checks `ps2_fall_normal` and falls back to `ps2_frsqrt_slow`, which also handles `0x7FFFFFFF` via `ps2_to_double`/`ps2_from_double`.
- Sqrt (VU0, lines 1218-1219):
  - `PS2_VSQRT(x)` -> `sqrtf(x)`: uses host `sqrtf`, so seeing `0x7FFFFFFF` will produce host NaN instead of `sqrt(PS2_MAX)`.
  - `PS2_VRSQRT(x)` -> `(1.0f / sqrtf(x))`: uses host `sqrtf`, so seeing `0x7FFFFFFF` will produce host NaN instead of `1.0 / sqrt(PS2_MAX)`.

STATUS: DONE