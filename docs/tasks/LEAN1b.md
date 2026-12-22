# Task LEAN1b - two corrections in tools/lean_regs.py. Implement this now.
Edit ONLY tools/lean_regs.py. Claude ran it: all 5 functions convert (output: logs/lean/lean_ab_funcs.inc, 9858 lines; read parts of it if useful).

## 1. No lambdas, no flush around memory accesses (speed)
`lean_flush`/`lean_reload` are `[&]` lambdas used ~200 times per function. MSVC will not inline them all, so every local becomes address-taken and lives in memory, which defeats the tool.
- Memory helpers (LEAN_READ*/LEAN_WRITE*): remove the FlushFn/ReloadFn parameters. Special path = `ctx->pc = pcv;` then runtime->LoadNN/StoreNN. No flush and no reload: checked in
  ps2_runtime.cpp, Load/Store use ctx only for exceptions and diagnostics, never read or change guest registers for a normal access.
- At the remaining flush points (calls, returns, eeCheckpointDue true-branch, GPR_VEC statements, fallbacks) write plain statements, not lambdas: per function emit
  `#define LEAN_FLUSH_<pc>() do { ... } while (0)` and `#define LEAN_RELOAD_<pc>() do { ... } while (0)` before the function and #undef them after it.
- No local may be captured by reference or have its address taken anywhere in a lean function. Other lambdas in the original body (if any) must be listed in the tool's output.
- GPR_VEC statements: flush only the source registers of that statement and reload only its destination, not everything.

## 2. `if (ctx->pc == 0x...u)` tests inside the body (bug)
Example in 0x3bf9a0 at lean_label_3bfac4: the test tells a resume in the delay slot from normal flow. The original stored ctx->pc just before it; the tool drops that store, so a stale value can take the
wrong branch. Keep the original `ctx->pc = ...` stores that can reach such a test by fallthrough (the stores of the branch/jump instruction directly before the label). After the test's own path has
been taken, ctx->pc must also have the value the original had wherever another such test can follow. If unsure, in functions that contain such a test keep every ctx->pc store that directly
precedes a label which is followed by a `ctx->pc ==` test. Print how many tests were found per function.

## 3. Multi-line fallbacks
`if (!runtime->dispatchGuestBranch(...)) { return; }` (indirect calls) must be recognised like PS2_DCALL: pc, FLUSH, the if with a plain `return;` inside, then RELOAD. No flush or reload inside the
braces: after a failed dispatch ctx is already correct and must not be overwritten with stale locals (the current output does that: reload/flush around `return;`). Check the PS2_DCALL false-branch the same way.

In the report give: the generated text for 0x3bfac0-0x3bfac8, one READ32 statement, and one GPR_VEC statement.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task LEAN1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK LEAN1b FINISHED ===` (or `=== TASK LEAN1b BLOCKED ===`) on its own line.