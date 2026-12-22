# Task DRAW1b: make NATIVE-DRAW1 compile (implement this now)

FIRST RULE: use only your file tools (read, search, edit). Do NOT run any terminal command, build, script or the game;
a single attempt ends the whole run.

## File (the only one to edit)
PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp, only the NATIVE-DRAW1 helpers (about lines 49667-50766),
drawSetup_native (about 51284-51424) and their call sites. No headers. Do not touch any other function.

## Ground truth (build log 2026-12-20)
- `error C2065: 'runtime': undeclared identifier` and `'ctx': undeclared identifier` at 49686, 49687, 49693, 49698.
  The log is cut after 8 errors, so the same fault exists in later helpers too.
- Cause: READ8/16/32/64/128 and WRITE8/16/32/64/128 (include/ps2_runtime_macros.h:627 on) expand to
  `runtime->Load32(rdram, ctx, _addr)` for special addresses, so all three names `rdram`, `ctx` and `runtime`
  must be in scope wherever they are used.

## Do
1. Every DRAW1 helper that uses a READ*/WRITE* macro, or calls a helper that does, must take
   `uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime` as its first three parameters, in that order and with those
   names. This includes helpers that have `ctx` but no `runtime` today (drawVec4AddAndNormalize3, drawBuildLightingPacket).
   Keep the other parameters in their order.
2. Update every call site to match.
3. Do NOT switch to FAST_READ/FAST_WRITE, and do not add globals or redefine the macros: special addresses must keep working.
4. Do not change any logic, offset, constant or order of writes.
5. Then read all DRAW1 code once from 48985 to 51477 looking only for other compile errors: names used before they are
   declared, wrong argument count or type, missing casts, unused or misspelled variables, helper functions called before
   their definition without a forward declaration. Fix those, and list each one in the report.

## Acceptance
Compiles with MSVC / clang-cl, C++20 (Claude builds). Report: table of helpers changed, number of call sites updated, other
compile faults fixed, and any logic doubt you noticed but did NOT change.

Budget: prefix each step "[call N/40]", stop at 40. DO NOT build, DO NOT run the game, DO NOT commit.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task DRAW1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier.
Then end your chat reply with exactly `=== TASK DRAW1b FINISHED ===` (or `=== TASK DRAW1b BLOCKED ===`) on its own line.