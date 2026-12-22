#!/usr/bin/env python3
"""Generate register-cached (lean) versions of PS2Recomp translated functions.

Reads a list of guest function PCs, locates their translated C++ files in
recomp_source/, and emits a .inc file containing:
  - LEAN_ memory/register helpers
  - copy_<pc>(...) : original function body unchanged (only renamed)
  - lean_<pc>(...) : register-cached function body
  - static const LeanAbEntry kLeanAb[] = { ... };
"""

from __future__ import annotations

import argparse
import dataclasses
import pathlib
import re
import sys
from typing import Callable


LEAN_HELPERS = r"""#ifndef LEAN_HELPERS_DEFINED
#define LEAN_HELPERS_DEFINED

static PS2_FORCEINLINE uint8_t LEAN_Read8(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                          uint32_t pcv, uint32_t addr)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        return runtime->Load8(rdram, ctx, addr);
    }
    return Ps2FastRead8(rdram, addr);
}

static PS2_FORCEINLINE uint16_t LEAN_Read16(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                            uint32_t pcv, uint32_t addr)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        return runtime->Load16(rdram, ctx, addr);
    }
    return Ps2FastRead16(rdram, addr);
}

static PS2_FORCEINLINE uint32_t LEAN_Read32(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                            uint32_t pcv, uint32_t addr)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        return runtime->Load32(rdram, ctx, addr);
    }
    return Ps2FastRead32(rdram, addr);
}

static PS2_FORCEINLINE uint64_t LEAN_Read64(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                            uint32_t pcv, uint32_t addr)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        return runtime->Load64(rdram, ctx, addr);
    }
    return Ps2FastRead64(rdram, addr);
}

static PS2_FORCEINLINE __m128i LEAN_Read128(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                            uint32_t pcv, uint32_t addr)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        return runtime->Load128(rdram, ctx, addr);
    }
    return Ps2FastRead128(rdram, addr);
}

static PS2_FORCEINLINE void LEAN_Write8(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                        uint32_t pcv, uint32_t addr, uint8_t val)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        runtime->Store8(rdram, ctx, addr, val);
    }
    else
    {
        Ps2FastWrite8(rdram, addr, val);
    }
}

static PS2_FORCEINLINE void LEAN_Write16(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                         uint32_t pcv, uint32_t addr, uint16_t val)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        runtime->Store16(rdram, ctx, addr, val);
    }
    else
    {
        Ps2FastWriteT<uint16_t>(rdram, addr, val);
    }
}

static PS2_FORCEINLINE void LEAN_Write32(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                         uint32_t pcv, uint32_t addr, uint32_t val)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        runtime->Store32(rdram, ctx, addr, val);
    }
    else
    {
        Ps2FastWriteT<uint32_t>(rdram, addr, val);
    }
}

static PS2_FORCEINLINE void LEAN_Write64(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                         uint32_t pcv, uint32_t addr, uint64_t val)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        runtime->Store64(rdram, ctx, addr, val);
    }
    else
    {
        Ps2FastWriteT<uint64_t>(rdram, addr, val);
    }
}

static PS2_FORCEINLINE void LEAN_Write128(uint8_t *rdram, R5900Context *ctx, PS2Runtime *runtime,
                                          uint32_t pcv, uint32_t addr, __m128i val)
{
    if (PS2Runtime::isSpecialAddress(addr)) [[unlikely]]
    {
        ctx->pc = pcv;
        runtime->Store128(rdram, ctx, addr, val);
    }
    else
    {
        Ps2FastWriteT<__m128i>(rdram, addr, val);
    }
}

#define LEAN_READ8(pcv, addr) LEAN_Read8(rdram, ctx, runtime, (pcv), (uint32_t)(addr))
#define LEAN_READ16(pcv, addr) LEAN_Read16(rdram, ctx, runtime, (pcv), (uint32_t)(addr))
#define LEAN_READ32(pcv, addr) LEAN_Read32(rdram, ctx, runtime, (pcv), (uint32_t)(addr))
#define LEAN_READ64(pcv, addr) LEAN_Read64(rdram, ctx, runtime, (pcv), (uint32_t)(addr))
#define LEAN_READ128(pcv, addr) LEAN_Read128(rdram, ctx, runtime, (pcv), (uint32_t)(addr))

#define LEAN_WRITE8(pcv, addr, val) LEAN_Write8(rdram, ctx, runtime, (pcv), (uint32_t)(addr), (uint8_t)(val))
#define LEAN_WRITE16(pcv, addr, val) LEAN_Write16(rdram, ctx, runtime, (pcv), (uint32_t)(addr), (uint16_t)(val))
#define LEAN_WRITE32(pcv, addr, val) LEAN_Write32(rdram, ctx, runtime, (pcv), (uint32_t)(addr), (uint32_t)(val))
#define LEAN_WRITE64(pcv, addr, val) LEAN_Write64(rdram, ctx, runtime, (pcv), (uint32_t)(addr), (uint64_t)(val))
#define LEAN_WRITE128(pcv, addr, val) LEAN_Write128(rdram, ctx, runtime, (pcv), (uint32_t)(addr), (__m128i)(val))

#endif // LEAN_HELPERS_DEFINED
"""


HILO_SCALARS = ("hi", "lo", "hi1", "lo1")

RE_INSN_COMMENT = re.compile(r"^//\s*0x([0-9a-fA-F]+):")
RE_CTX_PC_STORE = re.compile(r"^ctx->pc\s*=\s*(.+);$")
RE_IN_DELAY_SLOT = re.compile(r"^ctx->in_delay_slot\s*=\s*(?:true|false);$")
RE_BRANCH_PC = re.compile(r"^ctx->branch_pc\s*=\s*.+;$")
RE_LABEL = re.compile(r"^(label_[0-9a-fA-F]+):\s*$")
RE_GOTO = re.compile(r"^goto\s+(label_[0-9a-fA-F]+);$")
RE_LAMBDA = re.compile(r"(?<!\[)\[[^\[\]]*\]\s*(?:\(|\{|mutable\b)")
RE_FUNC_HEADER = re.compile(
    r"^\s*void\s+[A-Za-z_][A-Za-z0-9_]*\s*\(\s*uint8_t\s*\*\s*rdram_in\s*,\s*R5900Context\s*\*\s*ctx_in\s*,\s*PS2Runtime\s*\*\s*runtime\s*\)\s*\{",
    re.MULTILINE,
)


@dataclasses.dataclass
class UsageInfo:
    used_gprs: set[int] = dataclasses.field(default_factory=set)
    dirty_gprs: set[int] = dataclasses.field(default_factory=set)
    used_f: set[int] = dataclasses.field(default_factory=set)
    dirty_f: set[int] = dataclasses.field(default_factory=set)
    used_vf: set[int] = dataclasses.field(default_factory=set)
    dirty_vf: set[int] = dataclasses.field(default_factory=set)
    used_vu0_acc: bool = False
    dirty_vu0_acc: bool = False
    used_f_acc: bool = False
    dirty_f_acc: bool = False
    used_hilo: set[str] = dataclasses.field(default_factory=set)
    dirty_hilo: set[str] = dataclasses.field(default_factory=set)


@dataclasses.dataclass
class Stats:
    instructions: int = 0
    converted: int = 0
    fallback: int = 0
    flush_points: int = 0
    pc_tests: int = 0
    fallback_lines: list[str] = dataclasses.field(default_factory=list)
    lambda_lines: list[str] = dataclasses.field(default_factory=list)


def split_top_level_args(arg_str: str) -> list[str]:
    """Split a C++ macro/function argument list respecting (), [], {}, strings, chars."""
    args: list[str] = []
    cur: list[str] = []
    depth = 0
    i = 0
    n = len(arg_str)
    while i < n:
        ch = arg_str[i]
        if ch in ('"', "'"):
            quote = ch
            cur.append(ch)
            i += 1
            while i < n:
                c2 = arg_str[i]
                cur.append(c2)
                if c2 == "\\" and i + 1 < n:
                    i += 1
                    cur.append(arg_str[i])
                elif c2 == quote:
                    break
                i += 1
        elif ch in ("(", "[", "{"):
            depth += 1
            cur.append(ch)
        elif ch in (")", "]", "}"):
            depth -= 1
            cur.append(ch)
        elif ch == "," and depth == 0:
            args.append("".join(cur).strip())
            cur = []
            i += 1
            continue
        else:
            cur.append(ch)
        i += 1
    tail = "".join(cur).strip()
    if tail or args:
        args.append(tail)
    return args


def replace_macro_calls(text: str, macro_name: str, replacer: Callable[[list[str]], str]) -> str:
    """Replace all calls to macro_name(...) with replacer(args), handling nested parens."""
    pattern = re.compile(r"\b" + re.escape(macro_name) + r"\s*\(")
    out: list[str] = []
    pos = 0
    while True:
        m = pattern.search(text, pos)
        if not m:
            out.append(text[pos:])
            break
        out.append(text[pos:m.start()])
        i = m.end()
        depth = 1
        n = len(text)
        while i < n and depth > 0:
            ch = text[i]
            if ch in ('"', "'"):
                quote = ch
                i += 1
                while i < n:
                    if text[i] == "\\" and i + 1 < n:
                        i += 2
                        continue
                    if text[i] == quote:
                        break
                    i += 1
            elif ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
            i += 1
        if depth != 0:
            out.append(text[m.start():])
            break
        inner = text[m.end():i - 1]
        args = split_top_level_args(inner)
        # Recursively transform arguments first for nested macros
        transformed_args = [replace_macro_calls(a, macro_name, replacer) for a in args]
        out.append(replacer(transformed_args))
        pos = i
    return "".join(out)


def find_macro_calls(text: str, macro_name: str) -> list[list[str]]:
    """Return argument lists for every call to macro_name(...) in text."""
    calls: list[list[str]] = []

    def _collect(args: list[str]) -> str:
        calls.append(args)
        return f"{macro_name}({', '.join(args)})"

    replace_macro_calls(text, macro_name, _collect)
    return calls


def extract_function_body(source: str) -> tuple[str, str] | None:
    """Return (func_name_or_header, body_inside_braces) or None."""
    m = RE_FUNC_HEADER.search(source)
    if not m:
        return None
    brace_start = m.end() - 1
    depth = 1
    i = m.end()
    n = len(source)
    while i < n and depth > 0:
        ch = source[i]
        if ch in ('"', "'"):
            quote = ch
            i += 1
            while i < n:
                if source[i] == "\\" and i + 1 < n:
                    i += 2
                    continue
                if source[i] == quote:
                    break
                i += 1
        elif ch == "/" and i + 1 < n and source[i + 1] == "/":
            nl = source.find("\n", i)
            i = n if nl == -1 else nl
            continue
        elif ch == "/" and i + 1 < n and source[i + 1] == "*":
            end_c = source.find("*/", i + 2)
            i = n if end_c == -1 else end_c + 2
            continue
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return m.group(0), source[brace_start + 1:i]
        i += 1
    return None


def scan_usage(body: str) -> UsageInfo:
    """Statically scan the function body for all used and dirty registers."""
    u = UsageInfo()

    # GPR reads
    for macro in ("GPR_U32", "GPR_S32", "GPR_U64", "GPR_S64", "GPR_VEC"):
        for args in find_macro_calls(body, macro):
            if len(args) >= 2:
                try:
                    reg = int(args[1], 0)
                except ValueError:
                    continue
                if 1 <= reg <= 31:
                    u.used_gprs.add(reg)

    # GPR writes
    for macro in ("SET_GPR_U32", "SET_GPR_S32", "SET_GPR_ZE32", "SET_GPR_U64", "SET_GPR_S64", "SET_GPR_VEC"):
        for args in find_macro_calls(body, macro):
            if len(args) >= 2:
                try:
                    reg = int(args[1], 0)
                except ValueError:
                    continue
                if 1 <= reg <= 31:
                    u.used_gprs.add(reg)
                    u.dirty_gprs.add(reg)

    # FPU f[n] reads and writes
    for m in re.finditer(r"\bctx->f\[(\d+)\]", body):
        idx = int(m.group(1))
        if 0 <= idx <= 31:
            u.used_f.add(idx)
    for m in re.finditer(r"\bctx->f\[(\d+)\]\s*=(?!=)", body):
        idx = int(m.group(1))
        if 0 <= idx <= 31:
            u.dirty_f.add(idx)
    for m in re.finditer(r"std::memcpy\s*\(\s*&\s*ctx->f\[(\d+)\]", body):
        idx = int(m.group(1))
        if 0 <= idx <= 31:
            u.used_f.add(idx)
            u.dirty_f.add(idx)

    # VU0 vf[n] reads and writes
    for m in re.finditer(r"\bctx->vu0_vf\[(\d+)\]", body):
        idx = int(m.group(1))
        if 0 <= idx <= 31:
            u.used_vf.add(idx)
    for m in re.finditer(r"\bctx->vu0_vf\[(\d+)\]\s*=(?!=)", body):
        idx = int(m.group(1))
        if 0 <= idx <= 31:
            u.dirty_vf.add(idx)
    for m in re.finditer(r"std::memcpy\s*\(\s*&\s*ctx->vu0_vf\[(\d+)\]", body):
        idx = int(m.group(1))
        if 0 <= idx <= 31:
            u.used_vf.add(idx)
            u.dirty_vf.add(idx)

    # vu0_acc
    if re.search(r"\bctx->vu0_acc\b", body):
        u.used_vu0_acc = True
    if re.search(r"\bctx->vu0_acc\s*=(?!=)", body):
        u.dirty_vu0_acc = True

    # f_acc
    if re.search(r"\bctx->f_acc\b", body) or "FPU_SET_ACC" in body:
        u.used_f_acc = True
    if re.search(r"\bctx->f_acc\s*=(?!=)", body) or "FPU_SET_ACC" in body:
        u.dirty_f_acc = True

    # hi, lo, hi1, lo1
    for sc in HILO_SCALARS:
        if re.search(rf"\bctx->{sc}\b", body):
            u.used_hilo.add(sc)
        if re.search(rf"\bctx->{sc}\s*=(?!=)", body):
            u.dirty_hilo.add(sc)

    return u


def replace_scalar_gprs(expr: str) -> str:
    """Replace GPR_U32/S32/U64/S64(ctx, n) with local r<n> expressions."""
    def _u32(args: list[str]) -> str:
        n = int(args[1], 0)
        return "0U" if n == 0 else f"static_cast<uint32_t>(r{n})"

    def _s32(args: list[str]) -> str:
        n = int(args[1], 0)
        return "0" if n == 0 else f"static_cast<int32_t>(static_cast<uint32_t>(r{n}))"

    def _u64(args: list[str]) -> str:
        n = int(args[1], 0)
        return "0ULL" if n == 0 else f"r{n}"

    def _s64(args: list[str]) -> str:
        n = int(args[1], 0)
        return "0LL" if n == 0 else f"static_cast<int64_t>(r{n})"

    expr = replace_macro_calls(expr, "GPR_U32", _u32)
    expr = replace_macro_calls(expr, "GPR_S32", _s32)
    expr = replace_macro_calls(expr, "GPR_U64", _u64)
    expr = replace_macro_calls(expr, "GPR_S64", _s64)
    return expr


def replace_set_gprs(stmt: str) -> str:
    """Replace SET_GPR_U32/S32/ZE32/U64/S64(ctx, n, val) with local r<n> assignments."""
    def _make_set(cast_expr: str) -> Callable[[list[str]], str]:
        def _fn(args: list[str]) -> str:
            n = int(args[1], 0)
            val = args[2]
            if n == 0:
                return f"(void)({val})"
            return f"r{n} = {cast_expr}({val})"
        return _fn

    stmt = replace_macro_calls(stmt, "SET_GPR_U32", _make_set("(uint64_t)(int64_t)(int32_t)"))
    stmt = replace_macro_calls(stmt, "SET_GPR_S32", _make_set("(uint64_t)(int64_t)(int32_t)"))
    stmt = replace_macro_calls(stmt, "SET_GPR_ZE32", _make_set("(uint64_t)(uint32_t)"))
    stmt = replace_macro_calls(stmt, "SET_GPR_U64", _make_set("(uint64_t)"))
    stmt = replace_macro_calls(stmt, "SET_GPR_S64", _make_set("(uint64_t)"))
    return stmt


def replace_fpu_vu0_hilo(text: str, usage: UsageInfo) -> str:
    """Replace ctx->f[n], ctx->vu0_vf[n], ctx->vu0_acc, ctx->f_acc, hi/lo with locals."""
    text = re.sub(r"\bctx->f\[(\d+)\]", lambda m: f"f{int(m.group(1))}", text)
    text = re.sub(r"\bctx->vu0_vf\[(\d+)\]", lambda m: f"vf{int(m.group(1))}", text)
    if usage.used_vu0_acc:
        text = re.sub(r"\bctx->vu0_acc\b", "vu0_acc", text)
    if usage.used_f_acc:
        text = re.sub(r"\bctx->f_acc\b", "f_acc", text)
        text = replace_macro_calls(text, "FPU_SET_ACC", lambda args: f"(f_acc = {args[1]})")
    for sc in usage.used_hilo:
        text = re.sub(rf"\bctx->{sc}\b", sc, text)
    return text


def replace_mem_macros(text: str, current_pc: str) -> str:
    """Replace READnn/READnnP and WRITEnn/WRITEnnP with LEAN_READnn / LEAN_WRITEnn."""
    for bits in ("8", "16", "32", "64", "128"):
        text = replace_macro_calls(
            text, f"READ{bits}P", lambda args, b=bits: f"LEAN_READ{b}({args[0]}, {args[1]})"
        )
        text = replace_macro_calls(
            text, f"READ{bits}", lambda args, b=bits, pc=current_pc: f"LEAN_READ{b}({pc}, {args[0]})"
        )
        text = replace_macro_calls(
            text, f"WRITE{bits}P", lambda args, b=bits: f"LEAN_WRITE{b}({args[0]}, {args[1]}, {args[2]})"
        )
        text = replace_macro_calls(
            text, f"WRITE{bits}", lambda args, b=bits, pc=current_pc: f"LEAN_WRITE{b}({pc}, {args[0]}, {args[1]})"
        )
    return text


def has_128bit_gpr_or_mmi(stmt: str) -> bool:
    """True if statement uses 128-bit GPR macros or MMI operations."""
    if "GPR_VEC" in stmt or "SET_GPR_VEC" in stmt:
        return True
    # Check for MMI PS2_P* macros (e.g. PS2_PADDW, PS2_QFSRV, etc.)
    if re.search(r"\bPS2_(?:P[A-Z0-9_]+|QFSRV|PROT3W|BLENDV_PS|MIN_EPI32|MAX_EPI32|SHUFFLE_EPI8|EXTRACT_EPI\w+)\b", stmt):
        return True
    return False


def transform_128bit_stmt(stmt: str, current_pc: str, usage: UsageInfo, indent: str, stats: Stats) -> list[str]:
    """Handle 128-bit GPR / MMI statements per Rule 1:
    write sources' locals back to ctx first, run statement, reload destination local.
    """
    out: list[str] = []
    # Collect source GPRs
    src_gprs: set[int] = set()
    for macro in ("GPR_VEC", "GPR_U32", "GPR_S32", "GPR_U64", "GPR_S64"):
        for args in find_macro_calls(stmt, macro):
            if len(args) >= 2:
                try:
                    reg = int(args[1], 0)
                except ValueError:
                    continue
                if 1 <= reg <= 31 and reg in usage.dirty_gprs:
                    src_gprs.add(reg)

    # Collect source VF / F / scalars referenced in RHS
    src_vfs: set[int] = set()
    for m in re.finditer(r"\bctx->vu0_vf\[(\d+)\]", stmt):
        idx = int(m.group(1))
        if idx in usage.dirty_vf:
            src_vfs.add(idx)

    src_fs: set[int] = set()
    for m in re.finditer(r"\bctx->f\[(\d+)\]", stmt):
        idx = int(m.group(1))
        if idx in usage.dirty_f:
            src_fs.add(idx)

    flushed_any = False
    for r in sorted(src_gprs):
        out.append(f"{indent}Ps2SetGprLo64(ctx, {r}, r{r});")
        flushed_any = True
    for vf in sorted(src_vfs):
        out.append(f"{indent}ctx->vu0_vf[{vf}] = vf{vf};")
        flushed_any = True
    for f_idx in sorted(src_fs):
        out.append(f"{indent}ctx->f[{f_idx}] = f{f_idx};")
        flushed_any = True
    if flushed_any:
        stats.flush_points += 1

    # Transform READ/WRITE inside the statement so special addresses flush/reload safely
    transformed_stmt = replace_mem_macros(stmt, current_pc)
    out.append(f"{indent}{transformed_stmt}")

    # Reload destination GPR / VF if written
    for macro in ("SET_GPR_VEC", "SET_GPR_U32", "SET_GPR_S32", "SET_GPR_ZE32", "SET_GPR_U64", "SET_GPR_S64"):
        for args in find_macro_calls(stmt, macro):
            if len(args) >= 2:
                try:
                    dst = int(args[1], 0)
                except ValueError:
                    continue
                if 1 <= dst <= 31 and dst in usage.used_gprs:
                    out.append(f"{indent}r{dst} = Ps2GprLo64(ctx, {dst});")

    for m in re.finditer(r"\bctx->vu0_vf\[(\d+)\]\s*=(?!=)", stmt):
        dst_vf = int(m.group(1))
        if dst_vf in usage.used_vf:
            out.append(f"{indent}vf{dst_vf} = ctx->vu0_vf[{dst_vf}];")

    stats.converted += 1
    return out


def is_recognized_stmt(stmt: str) -> bool:
    """Return True if stmt is a known, safely-transformable instruction statement."""
    s = stmt.strip()
    if not s:
        return True
    if s.startswith("//") or s.startswith("#"):
        return True
    if RE_LABEL.match(s) or RE_GOTO.match(s):
        return True
    if RE_CTX_PC_STORE.match(s) or RE_IN_DELAY_SLOT.match(s) or RE_BRANCH_PC.match(s):
        return True
    if s.startswith("const uint32_t jumpTarget"):
        return True
    if re.search(r"&\s*ctx->(?:f\[\d+\]|vu0_vf\[\d+\]|vu0_acc|f_acc|hi|lo|hi1|lo1)\b", s):
        return False
    if s.startswith(("SET_GPR_U32", "SET_GPR_S32", "SET_GPR_ZE32", "SET_GPR_U64", "SET_GPR_S64", "SET_GPR_VEC")):
        return True
    if re.match(r"^(?:WRITE(?:8|16|32|64|128)P?)\s*\(", s):
        return True
    if re.match(r"^ctx->(?:f\[\d+\]|vu0_vf\[\d+\]|vu0_acc|f_acc|fcr31|sa|hi|lo|hi1|lo1)\s*=", s):
        return True
    if s.startswith("FPU_SET_ACC"):
        return True
    if s.startswith("{") and s.endswith("}"):
        # Single-line block for lwc1, swc1, mtc1, mfc1, cvt, div.s, vu0 math, etc.
        if any(k in s for k in ("ctx->f[", "ctx->vu0_vf[", "ctx->vu0_acc", "ctx->fcr31", "PS2_V", "FPU_")):
            # Ensure no unexpected runtime-> or function(ctx) calls inside single-line block
            if "runtime->" not in s and "PS2_DCALL" not in s:
                return True
    return False


def transform_simple_stmt(
    stmt: str, current_pc: str, usage: UsageInfo, indent: str, stats: Stats, pc_hex: str
) -> list[str]:
    """Transform a single recognized (non-control-flow) statement."""
    if has_128bit_gpr_or_mmi(stmt):
        return transform_128bit_stmt(stmt, current_pc, usage, indent, stats)

    if not is_recognized_stmt(stmt):
        stats.fallback += 1
        stats.flush_points += 1
        stats.fallback_lines.append(stmt.strip())
        return [
            f"{indent}LEAN_FLUSH_{pc_hex}();",
            f"{indent}{stmt}",
            f"{indent}LEAN_RELOAD_{pc_hex}();",
        ]

    s = replace_mem_macros(stmt, current_pc)
    s = replace_set_gprs(s)
    s = replace_scalar_gprs(s)
    s = replace_fpu_vu0_hilo(s, usage)
    stats.converted += 1
    return [f"{indent}{s}"]


def build_flush_reload_macros(pc_hex: str, usage: UsageInfo) -> tuple[list[str], list[str]]:
    """Generate #define LEAN_FLUSH_<pc>() / LEAN_RELOAD_<pc>() and #undef lines."""
    flush_stmts: list[str] = []
    for r in sorted(usage.dirty_gprs):
        flush_stmts.append(f"Ps2SetGprLo64(ctx, {r}, r{r});")
    for f_idx in sorted(usage.dirty_f):
        flush_stmts.append(f"ctx->f[{f_idx}] = f{f_idx};")
    for vf_idx in sorted(usage.dirty_vf):
        flush_stmts.append(f"ctx->vu0_vf[{vf_idx}] = vf{vf_idx};")
    if usage.dirty_vu0_acc:
        flush_stmts.append("ctx->vu0_acc = vu0_acc;")
    if usage.dirty_f_acc:
        flush_stmts.append("ctx->f_acc = f_acc;")
    for sc in sorted(usage.dirty_hilo):
        flush_stmts.append(f"ctx->{sc} = {sc};")

    reload_stmts: list[str] = []
    for r in sorted(usage.used_gprs):
        reload_stmts.append(f"r{r} = Ps2GprLo64(ctx, {r});")
    for f_idx in sorted(usage.used_f):
        reload_stmts.append(f"f{f_idx} = ctx->f[{f_idx}];")
    for vf_idx in sorted(usage.used_vf):
        reload_stmts.append(f"vf{vf_idx} = ctx->vu0_vf[{vf_idx}];")
    if usage.used_vu0_acc:
        reload_stmts.append("vu0_acc = ctx->vu0_acc;")
    if usage.used_f_acc:
        reload_stmts.append("f_acc = ctx->f_acc;")
    for sc in sorted(usage.used_hilo):
        reload_stmts.append(f"{sc} = ctx->{sc};")

    def _format_macro(name: str, stmts: list[str]) -> list[str]:
        if not stmts:
            return [f"#define {name}() do {{}} while (0)"]
        out = [f"#define {name}() do {{ \\"]
        for st in stmts:
            out.append(f"    {st} \\")
        out.append("} while (0)")
        return out

    defines = _format_macro(f"LEAN_FLUSH_{pc_hex}", flush_stmts) + _format_macro(
        f"LEAN_RELOAD_{pc_hex}", reload_stmts
    )
    undefs = [f"#undef LEAN_FLUSH_{pc_hex}", f"#undef LEAN_RELOAD_{pc_hex}"]
    return defines, undefs


def transform_lines(
    lines: list[str],
    start_idx: int,
    usage: UsageInfo,
    stats: Stats,
    pc_hex: str,
    initial_pc: str = "0u",
    has_pc_tests: bool = False,
) -> tuple[list[str], int, str]:
    """Transform lines of a function body starting at start_idx.

    Returns (output_lines, next_idx, last_pc).
    """
    out: list[str] = []
    current_pc = initial_pc
    n = len(lines)
    i = start_idx

    while i < n:
        raw = lines[i]
        stripped = raw.strip()
        indent = raw[: len(raw) - len(raw.lstrip(" \t"))]

        if not stripped:
            out.append(raw)
            i += 1
            continue

        # Preprocessor directives
        if stripped.startswith("#"):
            out.append(raw)
            i += 1
            continue

        # Instruction comment
        m_insn = RE_INSN_COMMENT.match(stripped)
        if m_insn:
            current_pc = f"0x{m_insn.group(1)}u"
            stats.instructions += 1
            out.append(raw)
            i += 1
            continue

        # Other comments
        if stripped.startswith("//"):
            out.append(raw)
            i += 1
            continue

        # Labels
        m_lbl = RE_LABEL.match(stripped)
        if m_lbl:
            out.append(f"{indent}lean_{m_lbl.group(1)}:")
            i += 1
            continue

        # Goto
        m_goto = RE_GOTO.match(stripped)
        if m_goto:
            out.append(f"{indent}goto lean_{m_goto.group(1)};")
            stats.converted += 1
            i += 1
            continue

        # Drop in_delay_slot and branch_pc
        if RE_IN_DELAY_SLOT.match(stripped) or RE_BRANCH_PC.match(stripped):
            i += 1
            continue

        # ctx->pc = ...;
        m_pc = RE_CTX_PC_STORE.match(stripped)
        if m_pc:
            pc_rhs = m_pc.group(1).strip()
            if re.match(r"^0x[0-9a-fA-F]+u?$", pc_rhs):
                current_pc = pc_rhs if pc_rhs.endswith("u") else f"{pc_rhs}u"

            # Look ahead to next non-empty, non-comment line
            j = i + 1
            while j < n and (not lines[j].strip() or lines[j].strip().startswith("//")):
                j += 1
            next_s = lines[j].strip() if j < n else ""

            # Keep if followed by PS2_DCALL, dispatchGuestBranch, eeCheckpointDue (handled there),
            # #if (strict return diagnostics), end of block/function, or (when function has
            # ctx->pc == tests) a label, goto, or ctx->pc == test.
            if (
                next_s.startswith("if (!PS2_DCALL(")
                or next_s.startswith("if (!runtime->dispatchGuestBranch(")
                or next_s.startswith("#if")
                or next_s == ""
                or next_s == "}"
                or ("runtime->" in next_s and "eeCheckpointDue" not in next_s)
                or (
                    has_pc_tests
                    and (
                        RE_LABEL.match(next_s)
                        or RE_GOTO.match(next_s)
                        or next_s.startswith("if (ctx->pc ==")
                    )
                )
            ):
                out.append(raw)
            # Otherwise drop per-instruction ctx->pc store (including before eeCheckpointDue,
            # where it will be emitted inside the if (eeCheckpointDue()) branch).
            i += 1
            continue

        # if (!PS2_DCALL(...)) { return; }
        if stripped.startswith("if (!PS2_DCALL("):
            out.append(f"{indent}LEAN_FLUSH_{pc_hex}();")
            stats.flush_points += 1
            out.append(raw)
            i += 1
            if not stripped.endswith("}"):
                while i < n:
                    out.append(lines[i])
                    if lines[i].strip() == "}":
                        i += 1
                        break
                    i += 1
            out.append(f"{indent}LEAN_RELOAD_{pc_hex}();")
            stats.converted += 1
            continue

        # if (!runtime->dispatchGuestBranch(...)) { return; }
        if stripped.startswith("if (!runtime->dispatchGuestBranch("):
            out.append(f"{indent}LEAN_FLUSH_{pc_hex}();")
            stats.flush_points += 1
            out.append(raw)
            i += 1
            if not stripped.endswith("}"):
                while i < n:
                    out.append(lines[i])
                    if lines[i].strip() == "}":
                        i += 1
                        break
                    i += 1
            out.append(f"{indent}LEAN_RELOAD_{pc_hex}();")
            stats.converted += 1
            continue

        # if (runtime->eeCheckpointDue()) { return; }
        if stripped.startswith("if (runtime->eeCheckpointDue())"):
            out.append(raw)
            out.append(f"{indent}    ctx->pc = {current_pc};")
            out.append(f"{indent}    LEAN_FLUSH_{pc_hex}();")
            stats.flush_points += 1
            i += 1
            if not stripped.endswith("}"):
                while i < n:
                    out.append(lines[i])
                    if lines[i].strip() == "}":
                        i += 1
                        break
                    i += 1
            stats.converted += 1
            continue

        # Multi-line block { ... } or if (ctx->pc == ...) { ... }
        if (stripped == "{" or stripped.startswith("if (ctx->pc ==")) and stripped.endswith("{"):
            # Find matching closing }
            depth = 1
            k = i + 1
            while k < n and depth > 0:
                ls = lines[k].strip()
                # Count braces outside strings/comments simply for generated code
                if not ls.startswith("//"):
                    depth += ls.count("{") - ls.count("}")
                k += 1
            block_end = k - 1  # index of closing "}"

            # Check if this is a JR $ra return block
            block_text = "\n".join(lines[i:block_end + 1])
            if "PS2Runtime::GuestBranchKind::Return" in block_text:
                out.append(raw)
                inner_idx = i + 1
                strict_emitted = False
                while inner_idx < block_end:
                    iraw = lines[inner_idx]
                    istrip = iraw.strip()
                    iindent = iraw[: len(iraw) - len(iraw.lstrip(" \t"))]

                    if istrip.startswith("#if defined(PS2X_STRICT_RETURN_DIAGNOSTICS)"):
                        out.append(f"{iindent}LEAN_FLUSH_{pc_hex}();")
                        stats.flush_points += 1
                        strict_emitted = True
                        # Copy the #if ... #endif block verbatim
                        while inner_idx < block_end:
                            out.append(lines[inner_idx])
                            if lines[inner_idx].strip() == "#endif":
                                inner_idx += 1
                                break
                            inner_idx += 1
                        continue

                    if istrip.startswith("const uint32_t jumpTarget"):
                        s = replace_scalar_gprs(istrip)
                        out.append(f"{iindent}{s}")
                        stats.converted += 1
                        inner_idx += 1
                        continue

                    if RE_IN_DELAY_SLOT.match(istrip) or RE_BRANCH_PC.match(istrip):
                        inner_idx += 1
                        continue

                    m_ipc = RE_CTX_PC_STORE.match(istrip)
                    if m_ipc:
                        rhs = m_ipc.group(1).strip()
                        if rhs == "jumpTarget":
                            out.append(iraw)
                        else:
                            if re.match(r"^0x[0-9a-fA-F]+u?$", rhs):
                                current_pc = rhs if rhs.endswith("u") else f"{rhs}u"
                        inner_idx += 1
                        continue

                    if RE_INSN_COMMENT.match(istrip):
                        m2 = RE_INSN_COMMENT.match(istrip)
                        current_pc = f"0x{m2.group(1)}u"
                        stats.instructions += 1
                        out.append(iraw)
                        inner_idx += 1
                        continue

                    if not istrip or istrip.startswith("//"):
                        out.append(iraw)
                        inner_idx += 1
                        continue

                    res_lines = transform_simple_stmt(istrip, current_pc, usage, iindent, stats, pc_hex)
                    out.extend(res_lines)
                    inner_idx += 1

                if not strict_emitted:
                    out.append(f"{indent}    LEAN_FLUSH_{pc_hex}();")
                    stats.flush_points += 1
                out.append(lines[block_end])
                i = block_end + 1
                continue

            # Regular multi-line block (branch block, JALR block, if (ctx->pc == ...))
            header_line = replace_scalar_gprs(raw)
            out.append(header_line)
            inner_lines = lines[i + 1:block_end]
            transformed_inner, _, current_pc = transform_lines(
                inner_lines, 0, usage, stats, pc_hex, initial_pc=current_pc, has_pc_tests=has_pc_tests
            )
            out.extend(transformed_inner)
            out.append(lines[block_end])
            i = block_end + 1
            continue

        # Branch condition declaration: const bool branch_taken_... = ...;
        if stripped.startswith("const bool branch_taken_"):
            s = replace_scalar_gprs(stripped)
            s = replace_fpu_vu0_hilo(s, usage)
            out.append(f"{indent}{s}")
            stats.converted += 1
            i += 1
            continue

        # if (branch_taken_...) {
        if stripped.startswith("if (branch_taken_"):
            out.append(raw)
            i += 1
            continue

        # Closing brace of an inner block (e.g., if (branch_taken_...))
        if stripped == "}":
            out.append(raw)
            i += 1
            continue

        # Generic runtime-> or ctx-taking function call
        if "runtime->" in stripped or re.search(r"\b[A-Za-z_][A-Za-z0-9_]*\s*\([^;]*\bctx\b", stripped):
            # Check if it's a known macro we handle
            if not is_recognized_stmt(stripped):
                out.append(f"{indent}LEAN_FLUSH_{pc_hex}();")
                stats.flush_points += 1
                out.append(raw)
                out.append(f"{indent}LEAN_RELOAD_{pc_hex}();")
                stats.fallback += 1
                stats.fallback_lines.append(stripped)
                i += 1
                continue

        # Single-line instruction statement
        out.extend(transform_simple_stmt(stripped, current_pc, usage, indent, stats, pc_hex))
        i += 1

    return out, i, current_pc


def transform_function(pc_hex: str, cpp_text: str) -> tuple[str, str, Stats] | tuple[None, str, Stats]:
    """Produce (copy_fn_code, lean_fn_code, stats) or (None, skip_reason, stats)."""
    stats = Stats()
    extracted = extract_function_body(cpp_text)
    if extracted is None:
        return None, "could not locate function signature or matching closing brace", stats

    _, body = extracted
    if "R5900Context* __restrict ctx" not in body or "uint8_t* __restrict rdram" not in body:
        return None, "missing expected rdram/ctx prologue", stats

    sig_copy = f"static void copy_{pc_hex}(uint8_t* rdram_in, R5900Context* ctx_in, PS2Runtime *runtime) {{"
    sig_lean = f"static void lean_{pc_hex}(uint8_t* rdram_in, R5900Context* ctx_in, PS2Runtime *runtime) {{"

    copy_code = f"{sig_copy}{body}}}"

    usage = scan_usage(body)
    body_lines = body.splitlines()

    stats.pc_tests = sum(1 for ln in body_lines if ln.strip().startswith("if (ctx->pc =="))
    has_pc_tests = stats.pc_tests > 0

    for ln in body_lines:
        st = ln.strip()
        if st and not st.startswith("//") and RE_LAMBDA.search(st):
            stats.lambda_lines.append(st)

    # Locate prologue end (either switch (ctx->pc) { or first ctx->pc = ... / instruction)
    switch_idx = None
    for idx, line in enumerate(body_lines):
        if line.strip().startswith("switch (ctx->pc)"):
            switch_idx = idx
            break

    prologue_end = None
    if switch_idx is not None:
        prologue_end = switch_idx
    else:
        for idx, line in enumerate(body_lines):
            st = line.strip()
            if st.startswith("ctx->pc =") or RE_INSN_COMMENT.match(st):
                prologue_end = idx
                break

    if prologue_end is None:
        return None, "could not locate body start after prologue", stats

    lean_out: list[str] = []
    # Emit prologue lines
    lean_out.extend(body_lines[:prologue_end])

    indent = "    "
    # Declare locals without initializers (Rule 9: no goto may jump over initialized decl)
    for r in sorted(usage.used_gprs):
        lean_out.append(f"{indent}uint64_t r{r};")
    for f_idx in sorted(usage.used_f):
        lean_out.append(f"{indent}float f{f_idx};")
    for vf_idx in sorted(usage.used_vf):
        lean_out.append(f"{indent}__m128 vf{vf_idx};")
    if usage.used_vu0_acc:
        lean_out.append(f"{indent}__m128 vu0_acc;")
    if usage.used_f_acc:
        lean_out.append(f"{indent}float f_acc;")
    for sc in sorted(usage.used_hilo):
        lean_out.append(f"{indent}uint64_t {sc};")

    # Load all locals before switch
    for r in sorted(usage.used_gprs):
        lean_out.append(f"{indent}r{r} = Ps2GprLo64(ctx, {r});")
    for f_idx in sorted(usage.used_f):
        lean_out.append(f"{indent}f{f_idx} = ctx->f[{f_idx}];")
    for vf_idx in sorted(usage.used_vf):
        lean_out.append(f"{indent}vf{vf_idx} = ctx->vu0_vf[{vf_idx}];")
    if usage.used_vu0_acc:
        lean_out.append(f"{indent}vu0_acc = ctx->vu0_acc;")
    if usage.used_f_acc:
        lean_out.append(f"{indent}f_acc = ctx->f_acc;")
    for sc in sorted(usage.used_hilo):
        lean_out.append(f"{indent}{sc} = ctx->{sc};")

    # Emit flush/reload macros before the lean function (no lambdas)
    defines, undefs = build_flush_reload_macros(pc_hex, usage)

    cur_idx = prologue_end
    if switch_idx is not None:
        # Transform switch (ctx->pc) { ... }
        while cur_idx < len(body_lines):
            sline = body_lines[cur_idx]
            s_trimmed = sline.strip()
            if s_trimmed.startswith("case ") and "goto label_" in s_trimmed:
                sline = sline.replace("goto label_", "goto lean_label_")
            lean_out.append(sline)
            if s_trimmed == "}":
                cur_idx += 1
                break
            cur_idx += 1

    transformed_body, _, _ = transform_lines(
        body_lines, cur_idx, usage, stats, pc_hex, initial_pc=f"0x{pc_hex}u", has_pc_tests=has_pc_tests
    )
    lean_out.extend(transformed_body)

    # Ensure flush at function exit (fallthrough)
    lean_out.append(f"{indent}LEAN_FLUSH_{pc_hex}();")
    stats.flush_points += 1

    lean_body_str = "\n".join(lean_out)
    lean_code = "\n".join(defines) + f"\n{sig_lean}{lean_body_str}\n}}\n" + "\n".join(undefs)
    return copy_code, lean_code, stats


def parse_pc_list(list_path: pathlib.Path) -> list[str]:
    text = list_path.read_text(encoding="utf-8")
    pcs: list[str] = []
    for raw_line in text.splitlines():
        line = raw_line.split("#", 1)[0].strip()
        if not line:
            continue
        for tok in re.split(r"[\s,]+", line):
            tok = tok.strip()
            if not tok:
                continue
            if tok.lower().startswith("0x"):
                tok = tok[2:]
            pcs.append(tok.lower())
    return pcs


def find_source_file(recomp_dir: pathlib.Path, pc_hex: str) -> pathlib.Path | None:
    matches = sorted(recomp_dir.glob(f"sub_*_0x{pc_hex}.cpp"))
    if matches:
        return matches[0]
    padded = pc_hex.zfill(8).upper()
    candidate = recomp_dir / f"sub_{padded}_0x{pc_hex}.cpp"
    if candidate.exists():
        return candidate
    return None


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Generate lean register-cached functions for A/B testing.")
    parser.add_argument("--list", required=True, type=pathlib.Path, help="Path to list of hex PCs.")
    parser.add_argument("--out", required=True, type=pathlib.Path, help="Output .inc file path.")
    parser.add_argument("--recomp-dir", default=pathlib.Path("recomp_source"), type=pathlib.Path, help="Directory with sub_*.cpp files.")
    args = parser.parse_args(argv)

    pcs = parse_pc_list(args.list)
    if not pcs:
        print("Error: PC list is empty.", file=sys.stderr)
        return 1

    args.out.parent.mkdir(parents=True, exist_ok=True)

    sections: list[str] = [LEAN_HELPERS]
    entries: list[str] = []

    for pc in pcs:
        src_path = find_source_file(args.recomp_dir, pc)
        if src_path is None:
            print(f"[SKIP] 0x{pc}: source file not found in {args.recomp_dir}")
            continue

        cpp_text = src_path.read_text(encoding="utf-8")
        copy_code, lean_or_reason, stats = transform_function(pc, cpp_text)
        if copy_code is None:
            print(f"[SKIP] 0x{pc} ({src_path.name}): {lean_or_reason}")
            continue

        sections.append(f"// === 0x{pc} ({src_path.name}) ===")
        sections.append(copy_code)
        sections.append(lean_or_reason)
        entries.append(f"    {{0x{pc}u, copy_{pc}, lean_{pc}}},")

        print(
            f"[OK] 0x{pc} ({src_path.name}): "
            f"instructions={stats.instructions}, "
            f"converted={stats.converted}, "
            f"fallback={stats.fallback}, "
            f"flush_points={stats.flush_points}, "
            f"pc_tests={stats.pc_tests}"
        )
        for fb in stats.fallback_lines:
            print(f"    [FALLBACK] {fb}")
        for lam in stats.lambda_lines:
            print(f"    [LAMBDA] {lam}")

    sections.append("static const LeanAbEntry kLeanAb[] = {")
    sections.extend(entries)
    sections.append("};")

    args.out.write_text("\n\n".join(sections) + "\n", encoding="utf-8")
    print(f"Wrote {len(entries)} functions to {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
