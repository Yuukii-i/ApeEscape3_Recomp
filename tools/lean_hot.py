#!/usr/bin/env python3
"""
PERF-OPT3: Create a lean copy of hot translated functions in recomp_source/.

Usage:
    python tools/lean_hot.py --list <file> --backup <dir> [--dry] [--restore]
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Dict, List, Optional, Set, Tuple


MARKER = "// PERF-OPT3 lean copy"

FUNC_SIG_RE = re.compile(
    r"^void\s+([A-Za-z_][A-Za-z0-9_]*)\s*"
    r"\(\s*uint8_t\*\s*rdram_in\s*,\s*R5900Context\*\s*ctx_in\s*,\s*PS2Runtime\s*\*\s*runtime\s*\)\s*\{",
    re.MULTILINE,
)

SWITCH_PC_RE = re.compile(r"\bswitch\s*\(\s*ctx->pc\s*\)\s*\{")
COMPUTED_GOTO_RE = re.compile(r"\bgoto\s*\*")
CASE_GOTO_RE = re.compile(
    r"case\s+(0x[0-9a-fA-F]+)u?\s*:\s*goto\s+(label_[0-9a-fA-F]+)\s*;"
)
DEFAULT_BREAK_RE = re.compile(r"default\s*:\s*break\s*;")

DCALL_RE = re.compile(
    r"\bPS2_DCALL\s*\(\s*[^,]+,\s*(0x[0-9a-fA-F]+)u?\s*\)"
)
DISPATCH_BRANCH_RE = re.compile(
    r"\bdispatchGuestBranch\s*\(\s*[^,]+,\s*[^,]+,\s*[^,]+,\s*[^,]+,\s*(0x[0-9a-fA-F]+|0)u?\s*,"
)
CHECKPOINT_BEFORE_RE = re.compile(
    r"ctx->pc\s*=\s*(0x[0-9a-fA-F]+)u?\s*;\s*"
    r"if\s*\(\s*runtime->eeCheckpointDue\s*\(\s*\)\s*\)\s*\{\s*return\s*;\s*\}"
)
CHECKPOINT_INSIDE_RE = re.compile(
    r"if\s*\(\s*runtime->eeCheckpointDue\s*\(\s*\)\s*\)\s*\{\s*"
    r"ctx->pc\s*=\s*(0x[0-9a-fA-F]+)u?\s*;\s*return\s*;\s*\}"
)
GOTO_LABEL_RE = re.compile(r"\bgoto\s+(label_[0-9a-fA-F]+)\s*;")
LABEL_LINE_RE = re.compile(r"^([ \t]*)(label_[0-9a-fA-F]+):(.*)$")


@dataclass
class ProcessResult:
    addr: str
    filename: str
    status: str  # "modified", "would_modify", "skipped", "restored"
    cases_before: int = 0
    cases_after: int = 0
    labels_removed: int = 0
    reason: str = ""


def clean_cpp_preserve_offsets(text: str) -> str:
    """Replace comments and string/char literals with spaces while preserving offsets and newlines."""
    out = list(text)
    n = len(text)
    i = 0
    while i < n:
        ch = text[i]
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            out[i] = " "
            out[i + 1] = " "
            i += 2
            while i < n and text[i] != "\n":
                out[i] = " "
                i += 1
        elif ch == "/" and i + 1 < n and text[i + 1] == "*":
            out[i] = " "
            out[i + 1] = " "
            i += 2
            while i < n:
                if text[i] == "*" and i + 1 < n and text[i + 1] == "/":
                    out[i] = " "
                    out[i + 1] = " "
                    i += 2
                    break
                if text[i] != "\n":
                    out[i] = " "
                i += 1
        elif ch in ('"', "'"):
            quote = ch
            out[i] = " "
            i += 1
            while i < n:
                c = text[i]
                if c == "\\":
                    if text[i] != "\n":
                        out[i] = " "
                    i += 1
                    if i < n and text[i] != "\n":
                        out[i] = " "
                    i += 1
                    continue
                if c != "\n":
                    out[i] = " "
                i += 1
                if c == quote:
                    break
        else:
            i += 1
    return "".join(out)


def find_matching_brace(clean_text: str, open_brace_idx: int) -> int:
    """Return index of matching '}' for '{' at open_brace_idx, or -1 if unbalanced."""
    depth = 0
    n = len(clean_text)
    for i in range(open_brace_idx, n):
        ch = clean_text[i]
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return i
    return -1


def has_macro_with_label(text: str) -> bool:
    """Detect any #define macro that contains a label or goto."""
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        stripped = line.lstrip()
        if stripped.startswith("#") and re.match(r"#\s*define\b", stripped):
            macro_lines = [stripped]
            while macro_lines[-1].endswith("\\") and i + 1 < len(lines):
                i += 1
                macro_lines.append(lines[i])
            macro_text = " ".join(m.rstrip("\\") for m in macro_lines)
            macro_clean = clean_cpp_preserve_offsets(macro_text)
            # Strip "#define NAME" or "#define NAME(...)"
            m = re.match(r"#\s*define\s+[A-Za-z_][A-Za-z0-9_]*(?:\([^)]*\))?(.*)", macro_clean)
            body = m.group(1) if m else macro_clean
            if re.search(r"\blabel_[0-9a-fA-F]+\b", body):
                return True
            if re.search(r"(?:^|[;{}])\s*[A-Za-z_][A-Za-z0-9_]*\s*:(?!:)", body):
                return True
        i += 1
    return False


def check_prologue_before_switch(clean_prologue: str) -> bool:
    """Verify no statement with side effects precedes switch (ctx->pc)."""
    lines = []
    for line in clean_prologue.splitlines():
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        lines.append(s)
    joined = " ".join(lines)
    # Remove standard __restrict aliases and optional PS_LOG_ENTRY macro
    joined = re.sub(
        r"\buint8_t\s*\*\s*__restrict\s+rdram\s*=\s*rdram_in\s*;", "", joined
    )
    joined = re.sub(
        r"\bR5900Context\s*\*\s*__restrict\s+ctx\s*=\s*ctx_in\s*;", "", joined
    )
    joined = re.sub(
        r"\bPS_LOG_ENTRY\s*\([^)]*\)\s*;", "", joined
    )
    return joined.strip() == ""


def parse_address_list(list_path: Path) -> List[str]:
    """Read hex addresses (one per line) from list_path."""
    addrs: List[str] = []
    for raw_line in list_path.read_text(encoding="utf-8").splitlines():
        line = raw_line.split("#", 1)[0].strip()
        if not line:
            continue
        if line.lower().startswith("0x"):
            line = line[2:]
        if line.lower().endswith("u"):
            line = line[:-1]
        addrs.append(line.lower())
    return addrs


def build_recomp_index(recomp_dir: Path) -> Dict[str, Path]:
    """Map lowercase hex function address -> .cpp Path in recomp_dir."""
    index: Dict[str, Path] = {}
    pat = re.compile(r"_0x([0-9a-fA-F]+)\.cpp$", re.IGNORECASE)
    for entry in recomp_dir.rglob("*.cpp"):
        if entry.is_file():
            m = pat.search(entry.name)
            if m:
                index[m.group(1).lower()] = entry
    return index


def transform_file(
    path: Path, addr: str, backup_dir: Optional[Path], dry: bool
) -> ProcessResult:
    raw = path.read_bytes()
    bom = b"\xef\xbb\xbf" if raw.startswith(b"\xef\xbb\xbf") else b""
    nl = "\r\n" if b"\r\n" in raw else "\n"
    text = raw[len(bom):].decode("utf-8").replace("\r\n", "\n")

    if MARKER in text:
        return ProcessResult(addr, path.name, "skipped", reason="already marked PERF-OPT3 lean copy")

    if has_macro_with_label(text):
        return ProcessResult(addr, path.name, "skipped", reason="macro containing a label")

    clean_text = clean_cpp_preserve_offsets(text)

    if COMPUTED_GOTO_RE.search(clean_text):
        return ProcessResult(addr, path.name, "skipped", reason="computed goto")

    func_matches = list(FUNC_SIG_RE.finditer(clean_text))
    if len(func_matches) != 1:
        return ProcessResult(
            addr, path.name, "skipped", reason=f"expected 1 function definition, found {len(func_matches)}"
        )

    fm = func_matches[0]
    func_name = fm.group(1)
    func_sig_start = fm.start()
    func_open_brace = fm.end() - 1
    func_close_brace = find_matching_brace(clean_text, func_open_brace)
    if func_close_brace == -1:
        return ProcessResult(addr, path.name, "skipped", reason="unbalanced braces in function")

    clean_func_body = clean_text[func_open_brace + 1 : func_close_brace]
    switch_matches = list(SWITCH_PC_RE.finditer(clean_func_body))
    if len(switch_matches) == 0:
        return ProcessResult(addr, path.name, "skipped", reason="no switch (ctx->pc)")
    if len(switch_matches) > 1:
        return ProcessResult(addr, path.name, "skipped", reason="second switch on ctx->pc")

    sm = switch_matches[0]
    sw_rel_start = sm.start()
    sw_rel_open = sm.end() - 1
    sw_rel_close = find_matching_brace(clean_func_body, sw_rel_open)
    if sw_rel_close == -1:
        return ProcessResult(addr, path.name, "skipped", reason="unbalanced braces in switch (ctx->pc)")

    if not check_prologue_before_switch(clean_func_body[:sw_rel_start]):
        return ProcessResult(
            addr, path.name, "skipped", reason="statement with effects before switch (ctx->pc)"
        )

    clean_switch_inner = clean_func_body[sw_rel_open + 1 : sw_rel_close]
    orig_cases: List[Tuple[str, str]] = [
        (m.group(1), m.group(2)) for m in CASE_GOTO_RE.finditer(clean_switch_inner)
    ]
    remainder = CASE_GOTO_RE.sub("", clean_switch_inner)
    remainder = DEFAULT_BREAK_RE.sub("", remainder)
    if remainder.strip():
        return ProcessResult(
            addr, path.name, "skipped", reason="unrecognized construct inside switch (ctx->pc)"
        )

    # Determine kept addresses
    start_addr_int = int(addr, 16)
    keep_addrs: Set[int] = {start_addr_int}

    for m in DCALL_RE.finditer(clean_func_body):
        keep_addrs.add(int(m.group(1), 16))

    for m in DISPATCH_BRANCH_RE.finditer(clean_func_body):
        val = int(m.group(1), 16)
        if val != 0:
            keep_addrs.add(val)

    for m in CHECKPOINT_BEFORE_RE.finditer(clean_func_body):
        keep_addrs.add(int(m.group(1), 16))

    for m in CHECKPOINT_INSIDE_RE.finditer(clean_func_body):
        keep_addrs.add(int(m.group(1), 16))

    # Build new switch
    # Detect indentation of 'switch'
    raw_func_body = text[func_open_brace + 1 : func_close_brace]
    line_start = raw_func_body.rfind("\n", 0, sw_rel_start) + 1
    sw_indent = raw_func_body[line_start:sw_rel_start]
    if not sw_indent.strip():
        case_indent = sw_indent + "    "
    else:
        sw_indent = "    "
        case_indent = "        "

    orig_case_ints = {int(c_addr, 16) for c_addr, _ in orig_cases}
    kept_case_lines: List[str] = []
    if start_addr_int not in orig_case_ints:
        kept_case_lines.append(f"{case_indent}case 0x{start_addr_int:x}u: break;")
    for c_addr, c_label in orig_cases:
        if int(c_addr, 16) in keep_addrs:
            kept_case_lines.append(f"{case_indent}case {c_addr}u: goto {c_label};")
    kept_case_lines.append(
        f"{case_indent}default: {func_name}_full(rdram_in, ctx_in, runtime); return;"
    )

    new_switch = "switch (ctx->pc) {\n" + "\n".join(kept_case_lines) + f"\n{sw_indent}}}"

    lean_body_with_switch = (
        raw_func_body[:sw_rel_start] + new_switch + raw_func_body[sw_rel_close + 1 :]
    )

    # Find all labels still used by any goto in lean_body_with_switch
    clean_lean_body = clean_cpp_preserve_offsets(lean_body_with_switch)
    used_labels: Set[str] = set(GOTO_LABEL_RE.findall(clean_lean_body))

    # Remove unused labels while preserving all other lines, order, and PROBE lines
    out_lines: List[str] = []
    labels_removed = 0
    for line in lean_body_with_switch.splitlines(keepends=True):
        m = LABEL_LINE_RE.match(line.rstrip("\n"))
        if m and m.group(2) not in used_labels:
            labels_removed += 1
            rest = m.group(3)
            if rest.strip():
                has_nl = line.endswith("\n")
                out_lines.append(m.group(1) + rest.lstrip() + ("\n" if has_nl else ""))
            continue
        out_lines.append(line)

    lean_body = "".join(out_lines)

    # Build output file:
    # 1. Rename original function to static __declspec(noinline) void <name>_full(...) { ... } (body unchanged)
    orig_sig_line = text[func_sig_start : func_open_brace + 1]
    full_sig_line = f"static __declspec(noinline) void {func_name}_full(uint8_t* rdram_in, R5900Context* ctx_in, PS2Runtime *runtime) {{"
    lean_func = (
        f"\n\n{MARKER}\n"
        f"{orig_sig_line}{lean_body}}}"
    )

    new_text = (
        text[:func_sig_start]
        + full_sig_line
        + raw_func_body
        + "}"
        + lean_func
        + text[func_close_brace + 1 :]
    )

    cases_before = len(orig_cases)
    cases_after = len(kept_case_lines) - 1  # exclude default

    if not dry:
        if backup_dir is not None:
            backup_dir.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, backup_dir / path.name)
        out_bytes = bom + new_text.replace("\n", nl).encode("utf-8")
        path.write_bytes(out_bytes)

    return ProcessResult(
        addr=addr,
        filename=path.name,
        status="would_modify" if dry else "modified",
        cases_before=cases_before,
        cases_after=cases_after,
        labels_removed=labels_removed,
    )


def restore_files(
    addrs: Optional[List[str]],
    index: Dict[str, Path],
    recomp_dir: Path,
    backup_dir: Path,
    dry: bool,
) -> int:
    if not backup_dir.exists():
        print(f"Error: backup directory does not exist: {backup_dir}", file=sys.stderr)
        return 1

    restored = 0
    missing = 0
    if addrs is not None:
        targets: List[Tuple[str, Path]] = []
        for addr in addrs:
            p = index.get(addr)
            if p is None:
                print(f"[SKIP] 0x{addr}: file not found in {recomp_dir}")
                missing += 1
            else:
                targets.append((addr, p))
    else:
        targets = []
        for bfile in sorted(backup_dir.glob("*.cpp")):
            targets.append((bfile.name, recomp_dir / bfile.name))

    for label, dest in targets:
        src = backup_dir / dest.name
        if not src.exists():
            print(f"[SKIP] {dest.name} ({label}): not found in backup {backup_dir}")
            missing += 1
            continue
        if dry:
            print(f"[DRY-RESTORE] {src} -> {dest}")
        else:
            shutil.copy2(src, dest)
            print(f"[RESTORED] {dest.name}")
        restored += 1

    print(f"[TOTAL] restored={restored} skipped={missing}")
    return 0


def main(argv: Optional[List[str]] = None) -> int:
    parser = argparse.ArgumentParser(
        description="Create lean copies of hot translated functions in recomp_source/."
    )
    parser.add_argument(
        "--list",
        dest="list_file",
        help="File with one hex function address per line",
    )
    parser.add_argument(
        "--backup",
        required=True,
        help="Backup directory for original files",
    )
    parser.add_argument(
        "--dry",
        action="store_true",
        help="Dry run: do not write any files or backups",
    )
    parser.add_argument(
        "--restore",
        action="store_true",
        help="Restore original files from --backup",
    )
    parser.add_argument(
        "--recomp-dir",
        default=None,
        help="Path to recomp_source directory (default: auto-detect)",
    )
    args = parser.parse_args(argv)

    if args.recomp_dir:
        recomp_dir = Path(args.recomp_dir)
    else:
        cwd_recomp = Path("recomp_source")
        if cwd_recomp.is_dir():
            recomp_dir = cwd_recomp
        else:
            recomp_dir = Path(__file__).resolve().parent.parent / "recomp_source"

    if not recomp_dir.is_dir():
        print(f"Error: recomp_source directory not found: {recomp_dir}", file=sys.stderr)
        return 1

    backup_dir = Path(args.backup)
    index = build_recomp_index(recomp_dir)

    if args.restore:
        addrs = parse_address_list(Path(args.list_file)) if args.list_file else None
        return restore_files(addrs, index, recomp_dir, backup_dir, args.dry)

    if not args.list_file:
        parser.error("--list is required unless --restore is specified")

    addrs = parse_address_list(Path(args.list_file))
    results: List[ProcessResult] = []

    for addr in addrs:
        path = index.get(addr)
        if path is None:
            res = ProcessResult(addr=addr, filename="?", status="skipped", reason="file not found")
        else:
            res = transform_file(path, addr, backup_dir, args.dry)
        results.append(res)

        if res.status == "skipped":
            print(f"[SKIP] {res.filename} (0x{res.addr}): {res.reason}")
        else:
            tag = "DRY" if args.dry else "OK"
            print(
                f"[{tag}] {res.filename} (0x{res.addr}): "
                f"cases {res.cases_before} -> {res.cases_after}, "
                f"labels removed: {res.labels_removed}"
            )

    modified = sum(1 for r in results if r.status in ("modified", "would_modify"))
    skipped = sum(1 for r in results if r.status == "skipped")
    total_before = sum(r.cases_before for r in results if r.status in ("modified", "would_modify"))
    total_after = sum(r.cases_after for r in results if r.status in ("modified", "would_modify"))
    total_labels = sum(r.labels_removed for r in results if r.status in ("modified", "would_modify"))

    print(
        f"[TOTAL] processed={len(results)} modified={modified} skipped={skipped} "
        f"cases_before={total_before} cases_after={total_after} labels_removed={total_labels}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
