Task OPT3

Implemented `tools/lean_hot.py` (Python 3, standard library only) and created `docs/tasks/opt3_list.txt` without modifying `recomp_source/` or running any terminal commands.

## Deliverables
- `tools/lean_hot.py`:
  - CLI: `--list <file>`, `--backup <dir>`, `[--dry]`, `[--restore]`, and optional `--recomp-dir`.
  - Renames the original function to `static __declspec(noinline) void <name>_full(uint8_t* rdram_in, R5900Context* ctx_in, PS2Runtime *runtime)` with its body byte-for-byte unchanged.
  - Emits a `// PERF-OPT3 lean copy` under the original function name and signature, keeping only the function start case (adding `case 0x<start>u: break;` if absent from the original switch), `PS2_DCALL` / `dispatchGuestBranch` fallthrough return points, and `ctx->pc` assignments before `return` after `eeCheckpointDue()`, with `default: <name>_full(rdram_in, ctx_in, runtime); return;`.
  - Removes labels no longer referenced by any `goto` or kept `case` while preserving all statements, order, and `PROBE` lines.
  - Skips files already containing `// PERF-OPT3 lean copy` (idempotent) or containing unrecognized constructs (computed goto, missing/multiple `switch (ctx->pc)`, macros with labels, unexpected prologue statements before `switch (ctx->pc)`, or unrecognized switch clauses) and prints the reason.
  - Preserves original file UTF-8 BOM and line endings (`\r\n` vs `\n`), backs up originals before writing, and supports `--dry` and `--restore`.
- `docs/tasks/opt3_list.txt`:
  - Lists the 12 target hex addresses (`3bf9a0`, `441f70`, `101618`, `102018`, `26831c`, `52028c`, `51f6bc`, `35ab88`, `2805b8`, `27b8dc`, `4dd1ec`, `16ba50`), one per line.

## Verification
- Not executed (per task constraint: file tools only, no terminal commands run).

STATUS: DONE
