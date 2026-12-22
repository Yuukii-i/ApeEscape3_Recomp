Task BIG1a

## Summary
Implemented Parts 1, 2, 3, 4 (A and C), 5, 6, and 7. Blocked on Part 4 for File B (`ee_gfx_decomp.cpp`, 51,885 lines) because no text-search tool is available in this environment, terminal commands are forbidden, and `read_file` (max 800 lines/call) cannot scan 51,885 lines within the 40-call budget.

## Per-Part Details

### Part 1: Guest Memory Access (`PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h`)
- Added `#ifndef PS2_MEM_INLINE` (L25-L31): `__forceinline` on MSVC, `inline __attribute__((always_inline))` elsewhere.
- Guarded `g_an1` calls in `Ps2FastWrite32`, `Ps2FastWrite64`, `Ps2FastWrite128` under `#if defined(PS2X_GUEST_PROBES)` (L622-L645).
- Wrapped existing `READ*`/`WRITE*`/`READ*P`/`WRITE*P` macros under `#if defined(PS2X_GUEST_PROBES) || defined(PS2X_TRACE_GUEST_WRITES)` (L657-L853).
- Added `#else` fast-path implementation (L854-L1150):
  - `ps2RdSlow8/16/32/64/128` and `ps2RdSlowP8/16/32/64/128` (`PS2_NOINLINE`)
  - `ps2Rd8/16/32/64/128` and `ps2RdP8/16/32/64/128` (`PS2_MEM_INLINE`, `addr <= 0x01FFFFF0u` direct `rdram` / `std::memcpy` / `_mm_loadu_si128`, one level deep)
  - `ps2WrSlow8/16/32/64/128` and `ps2WrSlowP8/16/32/64/128` (`PS2_NOINLINE`)
  - `READ*`/`READ*P` macros calling `ps2Rd*`/`ps2RdP*`; `WRITE*`/`WRITE*P` `do {} while (0)` macros evaluating `addr` once and `val` once into typed locals with direct fast-path store.
- **Incomplete `PS2Runtime` handling**: Used `template <typename RuntimeT>` on all `ps2Rd*`/`ps2RdSlow*`/`ps2WrSlow*` helpers (calling `RuntimeT::isSpecialAddress`, `runtime->LoadN`, `runtime->StoreN`) so `ps2_runtime.h` did not need to be modified.

### Part 2: Float Helpers (`PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h`)
- Guarded `g_an1` checks in `ps2_fadd`, `ps2_fsub`, `ps2_fmul`, `ps2_fdiv`, `ps2_fsqrt`, `ps2_frsqrt` (L441-L456) and `ps2_vfinish` (L497-L504) under `#if defined(PS2X_GUEST_PROBES)`.

### Part 3: FPU Compares (`PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h`)
- Added `ps2_fkey(float)` (L1456-L1463).
- Updated `FPU_C_*_S` macros (L1501-L1516) to use `ps2_fkey` (and `0` for `F`/`UN`/`SF`/`NGLE`), removing all `isnan` calls.

### Part 4: Max/Min
- **File A (`PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h`)**: Added `ps2_fmax`, `ps2_fmin`, `ps2_vmax`, `ps2_vmin` (L1465-L1494) and macros `FPU_MAX_S`, `FPU_MIN_S`, `PS2_VMAX`, `PS2_VMIN` (L1496-L1499).
- **File C**:
  - `PS2Recomp/ps2xRecomp/src/lib/fpu_translator.cpp` (L96-L99): `COP1_S_MAX` -> `FPU_MAX_S`, `COP1_S_MIN` -> `FPU_MIN_S`.
  - `PS2Recomp/ps2xRecomp/src/lib/vu_translation_helpers.cpp` (L246, L265, L326, L340, L354, L459): `_mm_max_ps`/`_mm_min_ps` -> `PS2_VMAX`/`PS2_VMIN`.
- **File B (`PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp`)**: Inspected L1-L1600 and L51086-L51885 (no guest max/min sites in those ranges). Remaining ~49,485 lines could not be scanned without a search tool within the 40-call budget.

### Part 5: VU0 SQRT / RSQRT (`PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h`)
- Updated `PS2_VSQRT(x)` -> `ps2_fsqrt((float)(x))` and `PS2_VRSQRT(x)` -> `ps2_frsqrt(1.0f, (float)(x))` (L1614-L1615). Verified `ps2_frsqrt(a, b)` computes `a / sqrt(|b|)`.

### Part 6: `ps2_qfsrv` (`PS2Recomp/ps2xRuntime/include/ps2_runtime_macros.h`)
- Added fast path for `sa` in `8..120` with `(sa & 7u) == 0u` using 48-byte static table `T` and `_mm_shuffle_epi8` + `_mm_or_si128` (L1546-L1557).

### Part 7: Patch Script (`tools/patch_ps2_minmax.py`)
- Created `tools/patch_ps2_minmax.py` (L1-L78, stdlib only, `--check` default / `--apply`, byte-preserving, checks counts 253 / 382 / 28 / 29 / 1 before writing). Not executed per the no-terminal-command rule.

## Uncertainties
- Build/compilation and `tools/patch_ps2_minmax.py --check` were not run (forbidden by FIRST RULE).
- `ee_gfx_decomp.cpp` lines 1601-51085 were not scanned.

STATUS: BLOCKED - Cannot exhaustively scan 51,885-line ee_gfx_decomp.cpp for Part 4 within 40-call budget using only 800-line read_file chunks (no search tool available)
