# Task LEAN1 - tool that writes fast versions of translated functions. Implement this now.
Write NEW tools/lean_regs.py (Python 3, standard library only). Change nothing else (recomp_source/ is read-only). Claude runs the tool.
`python tools/lean_regs.py --list docs/tasks/lean1_list.txt --out logs/lean/lean_ab_funcs.inc`. Also write docs/tasks/lean1_list.txt with: 102018, 51f6bc, 26831c, 441f70, 3bf9a0.

## Why
Every guest instruction in recomp_source/sub_XXXXXXXX_0x*.cpp reads and writes registers through `ctx->` in memory and stores ctx->pc. MSVC cannot remove that. The lean
version keeps registers in C++ locals inside the function and writes them back only where somebody else can see them.

## Input (read the 5 files, and the macros in PS2Recomp/ps2xRuntime/include: ps2_runtime_macros.h, ps2_dcall.h, struct R5900Context in ps2_runtime.h)
Prologue, `switch (ctx->pc)` with resume cases, labels, one statement or block per instruction using GPR_*(ctx,n), SET_GPR_*(ctx,n,..), ctx->f[n], ctx->vu0_*, READnn/WRITEnn(P),
PS2_DCALL, runtime->dispatchGuestBranch, runtime->eeCheckpointDue, returns.

## Output file (.inc, included by src/lib/dev/lean_ab.cpp, which already includes the runtime headers)
For each function: `static void copy_<pc>(...)` = the original body unchanged except its name; `static void lean_<pc>(...)` = transformed; then
`static const LeanAbEntry kLeanAb[] = { {0x<pc>u, copy_<pc>, lean_<pc>}, ... };`. Make labels and helper names unique, and define helpers with a LEAN_ prefix.

## Transformation rules
1. GPR low 64 bits: a `uint64_t r<n>` local per used register. The SET_GPR_U32/S32/U64 macros write only the low 64 bits, so the upper half stays in ctx. Check each macro's exact extension
   rule in the header and copy it. Register 0 reads as 0 and is never written. Statements that use 128-bit registers (GPR_VEC, SET_GPR_VEC, lq/sq, MMI): write the sources' locals back to ctx first,
   run the original statement, then reload the destination's local.
2. ctx->f[n] -> `float f<n>`; ctx->vu0_vf[n] -> `__m128 vf<n>`; vu0_acc, hi/lo, FPU acc likewise if used. Leave any other ctx field in ctx. FPU compare flags: leave in ctx.
3. Dirty tracking is static: FLUSH = write back every local the function ever writes; RELOAD = read back every local it uses. (A flush may skip registers proven clean; simple and correct beats clever.)
   Load all locals before the `switch`, so every resume label starts with valid locals. A write before the switch (if any) comes first.
4. FLUSH + correct ctx->pc before, and RELOAD after: PS2_DCALL, dispatchGuestBranch, any other runtime-> call or function that takes ctx. FLUSH + pc before every return.
   eeCheckpointDue: if it returns true the function returns, so FLUSH only inside that branch; if it can change ctx when it returns false, say so in the report and flush around it.
5. Memory access: new helpers with the normal RAM path inline and the special-address path cold: `if (isSpecialAddress) [[unlikely]] { pc; FLUSH; runtime->LoadNN/StoreNN; RELOAD; }`.
   Keep the behaviour of the READ/WRITE macros (masking, the WRITEnnP pc argument, the fast path); drop only the probe checks (g_ps2wwLen, g_an1).
6. Drop the per-instruction `ctx->pc = ...`, `in_delay_slot` and `branch_pc` stores, except the pc stores of rules 4 and 5. ctx->pc at each return must equal the original's.
7. Keep operation order, float helpers (ps2_fadd ...) and delay-slot behaviour exactly. The branch condition is evaluated before the delay slot, as in the original.
8. Any statement the tool does not recognise: FLUSH, the original statement, RELOAD, and print it. If a function cannot be done safely, skip it with a reason. Never guess.
9. Print per function: instructions, statements converted, fallback statements, flush points.
Check by hand, by reading, that the rules produce valid C++ for sub_00441F70 and the first 100 lines of sub_00102018: no goto may jump over an initialised declaration (declare locals first, without
initialisers, or assign after), no macro is used with a name that no longer exists, and no lambda captures `ctx` incorrectly. Include the expected output for 8 instructions in the report.
## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task LEAN1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK LEAN1 FINISHED ===` (or `=== TASK LEAN1 BLOCKED ===`) on its own line.