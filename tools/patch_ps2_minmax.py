#!/usr/bin/env python3
"""Patch PS2 FPU/VU min/max sites and PROBE-T123 in recomp_source/*.cpp."""  # BIG1

import argparse
import re
import sys
from pathlib import Path

EXPECTED = {
    "fpu_max": 253,
    "fpu_min": 382,
    "vu_vmax": 28,
    "vu_vmin": 29,
    "probe_t123": 1,
}

RE_FPU_MAX = re.compile(rb"ctx->f\[(\d+)\] = std::max\(ctx->f\[(\d+)\], ctx->f\[(\d+)\]\);")
RE_FPU_MIN = re.compile(rb"ctx->f\[(\d+)\] = std::min\(ctx->f\[(\d+)\], ctx->f\[(\d+)\]\);")
RE_VU_VMAX = re.compile(rb"_mm_max_ps\(ctx->vu0_vf\[")
RE_VU_VMIN = re.compile(rb"_mm_min_ps\(ctx->vu0_vf\[")
RE_PROBE_T123 = re.compile(rb"(?m)^([ \t]*)[^\r\n]*PROBE-T123[^\r\n]*(?=\r?\n|$)")

PROBE_T123_REPL = (
    rb"\1ctx->fcr31 = (FPU_C_OLT_S(ctx->f[0], ctx->f[20])) "
    rb"? (ctx->fcr31 | 0x800000) : (ctx->fcr31 & ~0x800000);"
)


def main() -> int:
    parser = argparse.ArgumentParser(description="Patch PS2 min/max sites in recomp_source/*.cpp")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--check", action="store_true", help="Count matching sites without writing (default)")
    group.add_argument("--apply", action="store_true", help="Apply patches to changed files")
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parent.parent
    recomp_dir = repo_root / "recomp_source"
    cpp_files = sorted(recomp_dir.glob("*.cpp"))

    counts = {k: 0 for k in EXPECTED}
    pending_writes: list[tuple[Path, bytes]] = []

    for path in cpp_files:
        data = path.read_bytes()
        updated = data

        updated, n = RE_FPU_MAX.subn(rb"ctx->f[\1] = FPU_MAX_S(ctx->f[\2], ctx->f[\3]);", updated)
        counts["fpu_max"] += n

        updated, n = RE_FPU_MIN.subn(rb"ctx->f[\1] = FPU_MIN_S(ctx->f[\2], ctx->f[\3]);", updated)
        counts["fpu_min"] += n

        updated, n = RE_VU_VMAX.subn(rb"PS2_VMAX(ctx->vu0_vf[", updated)
        counts["vu_vmax"] += n

        updated, n = RE_VU_VMIN.subn(rb"PS2_VMIN(ctx->vu0_vf[", updated)
        counts["vu_vmin"] += n

        if path.name == "sub_005EB374_0x5eb374.cpp":
            updated, n = RE_PROBE_T123.subn(PROBE_T123_REPL, updated)
            counts["probe_t123"] += n

        if args.apply and updated != data:
            pending_writes.append((path, updated))

    for key, exp in EXPECTED.items():
        print(f"{key}: {counts[key]} (expected {exp})")

    if counts != EXPECTED:
        print("Count mismatch; no files written.", file=sys.stderr)
        return 1

    if args.apply:
        for path, updated in pending_writes:
            path.write_bytes(updated)
        print(f"Updated {len(pending_writes)} file(s).")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
