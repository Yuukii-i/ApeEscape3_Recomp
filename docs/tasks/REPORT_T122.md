Task T122

## Changes
- Updated [fix_hidden_entries.py](file:///C:/ApeEscape3_Recomp/tools/fix_hidden_entries.py) to add `--ram <dump> [<dump> ...]` and `--out <path>` while keeping behaviour without `--ram` unchanged.
- `--ram` scans every 4-byte aligned little-endian word in each RAM dump for addresses in `[code_lo, code_hi)` with `(w & 3) == 0`.
- Added `read_insn(a)` (reads from the ELF segment first, falling back to RAM dumps at `a & 0x1FFFFFF`) and `is_plausible_ram_start(w)` (checks for `addiu sp,sp,-N` / `daddiu sp,sp,-N` at `w`, or `uncond` (`j`/`jr`/`b`/`bgez zero`) + delay slot with up to 3 `nop` padding words before `w`).
- Filters surviving candidates using `containing(w)` and `registered` (`not c or c[0] == w or w in registered`), prints `words in code range`, `passed filter`, `already handled`, `hidden entries to patch`, and the first 30 addresses with their containing generated `.cpp` filename.
- Added `--out <path>` to write surviving unpatched addresses (`0x%x`, one per line, addresses only), working with both `--dry` and normal patching runs.

## Existing ELF Scan Filter
- On line 214 (originally line 157) of `tools/fix_hidden_entries.py`, the existing ELF scan accepts a candidate `w` if:
  `uncond(word(w - 8)) or ((word(w) >> 16) == 0x27BD and (word(w) & 0x8000))`
  where `uncond` matches `j` (`op == 2`), `jr` (`op == 0, func == 8`), `beq zero, zero` (`op == 4, rs == 0, rt == 0`), and `bgez zero` (`op == 1, rs == 0, rt == 1`), and `0x27BD` with bit 15 set matches `addiu sp,sp,-N` (it does not allow `nop` padding after the delay slot and does not check `daddiu sp,sp,-N`).

## Verification
- Not run (no shell commands permitted per task constraints); verified by reading the edited file.

STATUS: DONE
