# Task BIG1a: cheaper guest memory access and PS2 float rules (implement this now)

FIRST RULE: use only your file tools (read, search, edit). Do NOT run any terminal command, build, script or the game;
a single attempt ends the whole run. Header edits are intended here (one planned full rebuild). Never open or edit recomp_source/.

## Files (nothing else)
A = PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h
B = PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp (part 4 only)
C = PS2Recomp/ps2xRecomp/src/lib/fpu_translator.cpp:97-99 and vu_translation_helpers.cpp:246,265,326,340,354,459
D = tools/patch_ps2_minmax.py (new)

## Ground truth
- Each guest load/store in the generated code goes through a lambda, isSpecialAddress (profiled as a REAL call), a probe range check
  (g_ps2wwLen) and g_an1. 458,000 sites. Addresses below 32 MB are never special. WRITE8/16/32/64 evaluate `val` twice (a trap).
- Multi-level __forceinline in these macros once exhausted the compiler heap (C1002): new helpers must be ONE level deep.
- PS2 FPU has no NaN/Inf: 0x7FFFFFFF is the largest number. `c.lt.s` against it must be true; today it is NaN -> false, which
  freezes the car monkeys (confirmed). std::max/std::min on ctx->f have the same fault.

## Do
1. Memory. New define PS2X_GUEST_PROBES (default off). `#if defined(PS2X_GUEST_PROBES) || defined(PS2X_TRACE_GUEST_WRITES)` keeps
   today's READ*/WRITE* and READ*P/WRITE*P macros byte for byte; `#else` uses new ones:
   - `#define PS2_MEM_INLINE __forceinline` on MSVC (else `inline __attribute__((always_inline))`), overridable with #ifndef.
   - ps2Rd8/16/32/64/128(rdram, ctx, runtime, addr): `if (addr <= 0x01FFFFF0u) [[likely]]` one direct unaligned load from rdram+addr,
     written in the function itself (memcpy or _mm_loadu_si128, no other helper); else return ps2RdSlowN(...).
   - ps2RdSlowN: PS2_NOINLINE, does exactly what today's macro does (special -> runtime->LoadN, else Ps2FastReadN). The P variants
     get ps2RdPN(rdram, ctx, runtime, pcv, addr) and a slow helper that sets ctx->pc = pcv ONLY when the address is special, as today.
   - WRITE macros: do{}while(0) blocks; evaluate addr once, then val ONCE into a typed local; fast path stores directly in the macro
     body; else ps2WrSlowN / ps2WrSlowPN (NOINLINE, today's behaviour without the probes).
   - Ps2FastWrite32/64/128: g_an1 line only under PS2X_GUEST_PROBES.
   PS2Runtime may be incomplete where A is parsed: if so keep the slow helpers valid (templates on the runtime type, or declare in A and
   define inline in ps2_runtime.h's tail). Say in the report which you used. Callers without `ctx`/`runtime` in scope must still compile.
2. Float helpers: the g_an1 tests in ps2_fadd/fsub/fmul/fdiv/fsqrt/frsqrt (about :434) and ps2_vfinish only under PS2X_GUEST_PROBES.
3. Compares. `inline int32_t ps2_fkey(float)`: bits; magnitude (bits & 0x7FFFFFFF) < 0x00800000 -> 0; negative -> -magnitude;
   else magnitude. EQ/UEQ/SEQ/NGL: keys equal. OLT/ULT/LT/NGE: key a < key b. OLE/ULE/LE/NGT: key a <= key b. F/UN/SF/NGLE: 0.
   No isnan left in the FPU_C_* macros.
4. Max/min as on the EE (raw bits, denormals kept): FPU_MAX_S(a,b): both negative -> the smaller signed int32, else the larger; FPU_MIN_S:
   both negative -> the larger, else the smaller. PS2_VMAX(a,b)/PS2_VMIN(a,b): the same per lane with SSE4.1 epi32 ops, __m128 in and out.
   In B replace only std::max/std::min/_mm_max_ps/_mm_min_ps/ternaries that translate guest max.s/min.s/vmax/vmini; leave host-side ones
   (sizes, bounding boxes for the renderer) alone and list every changed line. In C emit the new names.
5. PS2_VSQRT(x) -> ps2_fsqrt(x); PS2_VRSQRT(x) -> ps2_frsqrt(1.0f, x) (check the argument order in ps2_frsqrt first).
6. ps2_qfsrv, sa 8..120 with sa % 8 == 0: no loops, no store-then-load. With n = sa/8 and a static 48-byte table T = 16 x 0x80, 0..15,
   16 x 0x80: result = shuffle_epi8(rt, loadu(T+16+n)) | shuffle_epi8(rs, loadu(T+n)). All other sa values keep today's code.
7. D: Python, standard library only. `--check` (default) counts, `--apply` writes. In recomp_source/*.cpp, exact patterns only:
   `ctx->f[X] = std::max(ctx->f[Y], ctx->f[Z]);` -> FPU_MAX_S (253 sites), same for std::min -> FPU_MIN_S (382),
   `_mm_max_ps(` / `_mm_min_ps(` whose first argument is ctx->vu0_vf[ -> PS2_VMAX( / PS2_VMIN( (28 / 29). Also replace the single line
   marked PROBE-T123 in sub_005EB374_0x5eb374.cpp by
   `ctx->fcr31 = (FPU_C_OLT_S(ctx->f[0], ctx->f[20])) ? (ctx->fcr31 | 0x800000) : (ctx->fcr31 & ~0x800000);` keeping its indentation.
   Read/write bytes, keep line endings, write only changed files, print counts; exit 1 and write nothing if any count differs.

Mark changes // BIG1. Keep comments short.

## Acceptance
Compiles (Claude builds). Same results as before for all ordinary numbers and addresses; only exponent-255 and denormal compares and
max/min may differ. Report: per part, line ranges and anything you were unsure of.

Budget: prefix each step "[call N/40]", stop at 40. DO NOT build, DO NOT run the game, DO NOT commit.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task BIG1a`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier.
Then end your chat reply with exactly `=== TASK BIG1a FINISHED ===` (or `=== TASK BIG1a BLOCKED ===`) on its own line.
