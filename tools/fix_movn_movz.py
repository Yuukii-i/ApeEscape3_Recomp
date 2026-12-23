"""EE MOVZ/MOVN copy only the low 64 bits of rs; the upper half of rd is preserved.
The generated code copied all 128 bits. Patches recomp_source in place (idempotent).
Usage: python tools/fix_movn_movz.py [--dry] [--only NAME [NAME ...]]"""
import argparse, pathlib, re
from concurrent.futures import ThreadPoolExecutor

SRC = pathlib.Path(__file__).resolve().parent.parent / "recomp_source"
CMT = re.compile(rb"^\s*//\s*0x[0-9a-f]+:\s*0x[0-9a-f]+\s+(\S+)", re.I)
MOV = re.compile(rb"if \(GPR_U64\(ctx, (\d+)\) (==|!=) 0\) SET_GPR_VEC\(ctx, (\d+), GPR_VEC\(ctx, (\d+)\)\);")
OPS = {b"movn": b"!=", b"movz": b"=="}


def load(path):
    data = path.read_bytes()
    return path, data if b"SET_GPR_VEC(" in data else None


def patch(data):
    lines = data.split(b"\n")
    mnemonic = None
    counts = {b"movn": 0, b"movz": 0}
    skipped = []
    for i, line in enumerate(lines):
        comment = CMT.match(line)
        if comment:
            mnemonic = comment.group(1).lower()
            continue
        m = MOV.search(line)
        if not m:
            continue
        if OPS.get(mnemonic) != m.group(2):
            skipped.append(i + 1)
            continue
        t, op, d, s = m.groups()
        new = b"if (GPR_U64(ctx, %s) %s 0) SET_GPR_U64(ctx, %s, GPR_U64(ctx, %s));" % (t, op, d, s)
        lines[i] = line[:m.start()] + new + line[m.end():]
        counts[mnemonic] += 1
    return b"\n".join(lines), counts, skipped


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--dry", action="store_true", help="change nothing, print counts")
    ap.add_argument("--only", nargs="+", metavar="NAME", help="only these file names")
    args = ap.parse_args()

    paths = [SRC / n for n in args.only] if args.only else sorted(SRC.glob("sub_*.cpp"))
    movn = movz = files = 0
    skipped = []
    with ThreadPoolExecutor(max_workers=16) as pool:
        for path, data in pool.map(load, paths):
            if data is None:
                continue
            new, counts, skips = patch(data)
            skipped += [f"{path.name}:{n}" for n in skips]
            movn += counts[b"movn"]
            movz += counts[b"movz"]
            if new != data:
                files += 1
                if not args.dry:
                    path.write_bytes(new)
    print(f"movn={movn} movz={movz} files={files} skipped={len(skipped)} dry={args.dry}")
    for s in skipped[:5]:
        print(f"  skipped {s}")


if __name__ == "__main__":
    main()
