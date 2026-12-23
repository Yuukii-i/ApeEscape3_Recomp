#!/usr/bin/env python3
"""Export skinned/rigid I3D_BIN character models from EE RAM or AE3CAP captures to glTF (.glb) and OBJ."""

import argparse
import json
import math
import os
import struct
import sys
from typing import Dict, List, Optional, Tuple

import numpy as np

RAM_SIZE = 0x2000000
MIN_PTR = 0x1000
DMA_MAX_TAGS = 64
DMA_MAX_CALL_DEPTH = 8
DMA_MAX_BYTES = 1024 * 1024
MAX_TREE_NODES = 16384
MAX_TREE_DEPTH = 32
VL_TABLE = (32, 16, 8, 5)


def mask_ptr(addr: int) -> int:
    return addr & 0x1FFFFFF


def valid_ptr(ram_len: int, addr: int, need: int = 4) -> bool:
    a = mask_ptr(addr)
    return MIN_PTR <= a and a + need <= ram_len


def read_u8(ram: bytes, addr: int) -> Optional[int]:
    a = mask_ptr(addr)
    if a < 0 or a >= len(ram):
        return None
    return ram[a]


def read_u16(ram: bytes, addr: int) -> Optional[int]:
    a = mask_ptr(addr)
    if a < 0 or a + 2 > len(ram):
        return None
    return struct.unpack_from("<H", ram, a)[0]


def read_s16(ram: bytes, addr: int) -> Optional[int]:
    a = mask_ptr(addr)
    if a < 0 or a + 2 > len(ram):
        return None
    return struct.unpack_from("<h", ram, a)[0]


def read_u32(ram: bytes, addr: int) -> Optional[int]:
    a = mask_ptr(addr)
    if a < 0 or a + 4 > len(ram):
        return None
    return struct.unpack_from("<I", ram, a)[0]


def read_f32(ram: bytes, addr: int) -> Optional[float]:
    a = mask_ptr(addr)
    if a < 0 or a + 4 > len(ram):
        return None
    return struct.unpack_from("<f", ram, a)[0]


def read_mat4x4(ram: bytes, addr: int) -> Optional[np.ndarray]:
    a = mask_ptr(addr)
    if a < MIN_PTR or a + 64 > len(ram):
        return None
    arr = np.frombuffer(ram, dtype="<f4", count=16, offset=a).reshape((4, 4)).astype(np.float64)
    if not np.all(np.isfinite(arr)):
        return None
    return arr


def read_cstr(ram: bytes, addr: int, max_len: int = 128) -> str:
    a = mask_ptr(addr)
    if a < MIN_PTR or a >= len(ram):
        return ""
    end = min(len(ram), a + max_len)
    nul = ram.find(b"\x00", a, end)
    if nul == -1:
        nul = end
    raw = ram[a:nul]
    try:
        s = raw.decode("ascii", errors="replace")
    except Exception:
        return ""
    return "".join(ch for ch in s if 0x20 <= ord(ch) <= 0x7E)


def load_input(path: str) -> Tuple[bytes, Optional[int], Optional[List[int]]]:
    with open(path, "rb") as f:
        data = f.read()

    if len(data) == RAM_SIZE:
        return data, None, None

    if len(data) >= 16 and data[:7] in (b"AE3CAP1", b"AE3CAP2"):
        pc, ctx_size = struct.unpack_from("<II", data, 8)
        ram_off = 16 + ctx_size + 0x4000
        if ram_off + RAM_SIZE > len(data):
            raise ValueError(f"Capture file truncated: expected at least {ram_off + RAM_SIZE} bytes, got {len(data)}")
        gprs: List[int] = []
        for i in range(32):
            off = 16 + 16 * i
            if off + 4 <= 16 + ctx_size:
                gprs.append(struct.unpack_from("<I", data, off)[0])
            else:
                gprs.append(0)
        ram = data[ram_off : ram_off + RAM_SIZE]
        return ram, pc, gprs

    raise ValueError(f"Unsupported input file {path!r}: expected AE3CAP1/AE3CAP2 capture or 32 MB raw RAM")


def run_dma(ram: bytes, addr: int, call_depth: int = 0, out: Optional[bytearray] = None) -> bytearray:
    if out is None:
        out = bytearray()
    if call_depth > DMA_MAX_CALL_DEPTH:
        return out
    ram_len = len(ram)
    a = mask_ptr(addr)

    def append_bytes(src: int, length: int) -> None:
        if length <= 0 or len(out) >= DMA_MAX_BYTES:
            return
        s = mask_ptr(src)
        if s >= ram_len:
            return
        n = min(length, ram_len - s, DMA_MAX_BYTES - len(out))
        if n > 0:
            out.extend(ram[s : s + n])

    for _ in range(DMA_MAX_TAGS):
        if not valid_ptr(ram_len, a, 16) or len(out) >= DMA_MAX_BYTES:
            break
        w0 = read_u32(ram, a)
        w1 = read_u32(ram, a + 4)
        if w0 is None or w1 is None:
            break
        q = w0 & 0xFFFF
        tid = (w0 >> 28) & 7
        q_bytes = q * 16

        append_bytes(a + 8, 8)

        if tid in (3, 4):
            append_bytes(w1, q_bytes)
            a += 16
        elif tid == 0:
            append_bytes(w1, q_bytes)
            break
        elif tid == 1:
            append_bytes(a + 16, q_bytes)
            a += 16 + q_bytes
        elif tid == 2:
            append_bytes(a + 16, q_bytes)
            a = mask_ptr(w1)
        elif tid == 5:
            append_bytes(a + 16, q_bytes)
            run_dma(ram, w1, call_depth + 1, out)
            a += 16 + q_bytes
        else:
            append_bytes(a + 16, q_bytes)
            break

    return out


def vif_vecs(n: int, cl: int, wl: int) -> int:
    if wl <= cl or wl == 0:
        return n
    return cl * (n // wl) + min(n % wl, cl)


class VuMem:
    def __init__(self) -> None:
        self.data = np.zeros((1024, 4), dtype=np.float32)
        self.valid = [False] * 1024
        self.first_unpack_addr: Optional[int] = None


def run_vif(buf: bytes, vu: Optional[VuMem] = None) -> VuMem:
    if vu is None:
        vu = VuMem()
    i = 0
    buf_len = len(buf)
    mask = 0
    row = [0.0, 0.0, 0.0, 0.0]
    col = [0.0, 0.0, 0.0, 0.0]
    cl = 1
    wl = 1

    while i + 4 <= buf_len:
        w = struct.unpack_from("<I", buf, i)[0]
        i += 4
        cmd = (w >> 24) & 0x7F
        num = (w >> 16) & 0xFF
        imm = w & 0xFFFF

        if cmd >= 0x60:
            vn = ((cmd >> 2) & 3) + 1
            vl = VL_TABLE[cmd & 3]
            n = num if num else 256
            m = vif_vecs(n, cl, wl)
            bits = (16 * m // 8) if (cmd & 0xF) == 0xF else (vn * vl * m)
            size_bytes = ((bits + 31) // 32) * 4
            addr = imm & 0x3FF
            if vu.first_unpack_addr is None:
                vu.first_unpack_addr = addr
            um = (cmd & 0x10) != 0
            src = 0

            for k in range(n):
                fill = (wl > cl) and ((k % wl) >= cl)
                vals = [0.0, 0.0, 0.0, 0.0]
                has_vals = False
                if not fill:
                    if vl == 32 and i + (src + 1) * vn * 4 <= buf_len:
                        for c in range(vn):
                            vals[c] = struct.unpack_from("<f", buf, i + (src * vn + c) * 4)[0]
                        has_vals = True
                    src += 1
                    if vl != 32:
                        continue
                a = addr + (k if (cl <= wl or wl == 0) else (k // wl) * cl + (k % wl))
                if a >= 1024:
                    continue
                cur = vu.data[a].tolist() if vu.valid[a] else [0.0, 0.0, 0.0, 0.0]
                cyc = min(k % (wl if wl else 1), 3)
                for c in range(4):
                    mm = ((mask >> (8 * cyc + 2 * c)) & 3) if um else 0
                    if mm == 0 and has_vals:
                        if c < vn:
                            cur[c] = vals[c]
                        elif vn == 1:
                            cur[c] = vals[0]
                    elif mm == 1:
                        cur[c] = row[c]
                    elif mm == 2:
                        cur[c] = col[cyc]
                vu.data[a] = cur
                vu.valid[a] = True

            if size_bytes > buf_len - i:
                break
            i += size_bytes
        elif cmd == 0x01:
            cl = imm & 0xFF
            wl = (imm >> 8) & 0xFF
        elif cmd == 0x20:
            if i + 4 > buf_len:
                break
            mask = struct.unpack_from("<I", buf, i)[0]
            i += 4
        elif cmd == 0x30:
            if i + 16 > buf_len:
                break
            row = list(struct.unpack_from("<4f", buf, i))
            i += 16
        elif cmd == 0x31:
            if i + 16 > buf_len:
                break
            col = list(struct.unpack_from("<4f", buf, i))
            i += 16
        elif cmd in (0x50, 0x51):
            skip = imm * 16
            if skip > buf_len - i:
                break
            i += skip
        elif cmd == 0x4A:
            skip = (num if num else 256) * 8
            if skip > buf_len - i:
                break
            i += skip

    return vu


def decode_chain_b(buf: bytes) -> List[Tuple[Tuple[int, Tuple[float, float], Tuple[float, float, float]],
                                              Tuple[int, Tuple[float, float], Tuple[float, float, float]],
                                              Tuple[int, Tuple[float, float], Tuple[float, float, float]]]]:
    """Decode triangles with per-strip-entry (point, uv, colour) from Chain B VIF stream."""
    vu = VuMem()
    tris = []
    pending_strip: Optional[List[Tuple[int, int]]] = None
    strip_count: Optional[int] = None  # real vertex count of the current strip

    def flush_strip() -> None:
        nonlocal pending_strip, strip_count
        count, strip_count = strip_count, None
        if not pending_strip:
            return
        n = len(pending_strip)
        k = n
        if count is not None and max(3, n - 3) <= count <= n:
            k = count
        else:
            # No usable count: trim the zero padding
            min_k = (n - 3) if n > 3 else 0
            while k > min_k and pending_strip[k - 1][0] == 0 and pending_strip[k - 1][1] == 0:
                k -= 1

        def strip_entry(s: int) -> Tuple[int, Tuple[float, float], Tuple[float, float, float]]:
            pt = pending_strip[s][0] & 0x7FFF
            uv = (0.0, 0.0)
            if 0x2B + s < 1024 and vu.valid[0x2B + s]:
                u, v = float(vu.data[0x2B + s][0]), float(vu.data[0x2B + s][1])
                if math.isfinite(u) and math.isfinite(v):
                    uv = (u, v)
            col = (0.0, 0.0, 0.0)
            if 0x17 + s < 1024 and vu.valid[0x17 + s]:
                r, g, b = float(vu.data[0x17 + s][0]), float(vu.data[0x17 + s][1]), float(vu.data[0x17 + s][2])
                if math.isfinite(r) and math.isfinite(g) and math.isfinite(b):
                    col = (r, g, b)
            return (pt, uv, col)

        for j in range(2, k):
            xj = pending_strip[j][0]
            if (xj & 0x8000) == 0:
                t0 = pending_strip[j - 2][0] & 0x7FFF
                t1 = pending_strip[j - 1][0] & 0x7FFF
                t2 = xj & 0x7FFF
                s0, s1, s2 = j - 2, j - 1, j
                if j & 1:
                    t0, t1 = t1, t0
                    s0, s1 = s1, s0
                if t0 != t1 and t1 != t2 and t0 != t2:
                    tris.append((strip_entry(s0), strip_entry(s1), strip_entry(s2)))

        pending_strip = None

    i = 0
    buf_len = len(buf)
    mask = 0
    row = [0.0, 0.0, 0.0, 0.0]
    col = [0.0, 0.0, 0.0, 0.0]
    cl = 1
    wl = 1

    while i + 4 <= buf_len:
        w = struct.unpack_from("<I", buf, i)[0]
        i += 4
        cmd = (w >> 24) & 0x7F
        num = (w >> 16) & 0xFF
        imm = w & 0xFFFF

        if cmd >= 0x60:
            vn = ((cmd >> 2) & 3) + 1
            vl = VL_TABLE[cmd & 3]
            n = num if num else 256
            m = vif_vecs(n, cl, wl)
            bits = (16 * m // 8) if (cmd & 0xF) == 0xF else (vn * vl * m)
            size_bytes = ((bits + 31) // 32) * 4
            addr = imm & 0x3FF
            if vu.first_unpack_addr is None:
                vu.first_unpack_addr = addr
            um = (cmd & 0x10) != 0

            if m == n and vl == 16 and vn == 2 and addr == 3:
                if pending_strip is not None:
                    flush_strip()
                if i + n * 4 <= buf_len:
                    vals = struct.unpack_from(f"<{n * 2}H", buf, i)
                    pending_strip = [(vals[2 * k], vals[2 * k + 1]) for k in range(n)]
            else:
                # V4-32 x2 to address 0: the count is the last word of the second quadword
                if addr == 0 and n == 2 and vn == 4 and vl == 32 and i + 32 <= buf_len:
                    strip_count = struct.unpack_from("<I", buf, i + 28)[0]
                src = 0
                for k in range(n):
                    fill = (wl > cl) and ((k % wl) >= cl)
                    vals = [0.0, 0.0, 0.0, 0.0]
                    has_vals = False
                    if not fill:
                        if vl == 32 and i + (src + 1) * vn * 4 <= buf_len:
                            for c in range(vn):
                                vals[c] = struct.unpack_from("<f", buf, i + (src * vn + c) * 4)[0]
                            has_vals = True
                        src += 1
                        if vl != 32:
                            continue
                    a = addr + (k if (cl <= wl or wl == 0) else (k // wl) * cl + (k % wl))
                    if a >= 1024:
                        continue
                    cur = vu.data[a].tolist() if vu.valid[a] else [0.0, 0.0, 0.0, 0.0]
                    cyc = min(k % (wl if wl else 1), 3)
                    for c in range(4):
                        mm = ((mask >> (8 * cyc + 2 * c)) & 3) if um else 0
                        if mm == 0 and has_vals:
                            if c < vn:
                                cur[c] = vals[c]
                            elif vn == 1:
                                cur[c] = vals[0]
                        elif mm == 1:
                            cur[c] = row[c]
                        elif mm == 2:
                            cur[c] = col[cyc]
                    vu.data[a] = cur
                    vu.valid[a] = True

            if size_bytes > buf_len - i:
                break
            i += size_bytes
        elif cmd in (0x14, 0x15, 0x17):
            flush_strip()
        elif cmd == 0x01:
            cl = imm & 0xFF
            wl = (imm >> 8) & 0xFF
        elif cmd == 0x20:
            if i + 4 > buf_len:
                break
            mask = struct.unpack_from("<I", buf, i)[0]
            i += 4
        elif cmd == 0x30:
            if i + 16 > buf_len:
                break
            row = list(struct.unpack_from("<4f", buf, i))
            i += 16
        elif cmd == 0x31:
            if i + 16 > buf_len:
                break
            col = list(struct.unpack_from("<4f", buf, i))
            i += 16
        elif cmd in (0x50, 0x51):
            skip = imm * 16
            if skip > buf_len - i:
                break
            i += skip
        elif cmd == 0x4A:
            skip = (num if num else 256) * 8
            if skip > buf_len - i:
                break
            i += skip

    if pending_strip is not None:
        flush_strip()

    return tris


class BatchData:
    def __init__(self, mat_idx: int, cluster_list: List[int], chain_a: int, verts: int, chain_b: int) -> None:
        self.mat_idx = mat_idx
        self.cluster_list = cluster_list
        self.chain_a = chain_a
        self.verts = verts
        self.chain_b = chain_b
        self.pos_0x33: List[Tuple[int, int, int, int]] = []
        self.norm_0x33: List[Tuple[int, int, int, int]] = []
        self.weights_0x31: List[Tuple[int, int, int]] = []  # (pairs_ptr, cluster, pair_count)


class MeshData:
    def __init__(self, name: str) -> None:
        self.name = name
        self.inverse_binds: List[np.ndarray] = []
        self.cluster_count = 0
        self.batches: List[BatchData] = []


class MaterialData:
    def __init__(self, name: str) -> None:
        self.name = name
        self.tex_name = ""
        self.tex_id = 0


class MeshInstanceData:
    def __init__(self, mesh_idx: int, remap: List[int]) -> None:
        self.mesh_idx = mesh_idx
        self.remap = remap


class ParsedI3DBin:
    def __init__(self, base_addr: int) -> None:
        self.base_addr = base_addr
        self.max_addr = base_addr + 0x10
        self.bones: List[int] = []  # parent indices
        self.meshes: List[MeshData] = []
        self.mesh_instances: List[MeshInstanceData] = []
        self.materials: List[MaterialData] = []
        self.has_0x31 = False
        self.warnings: List[str] = []


def parse_0x33(ram: bytes, node_addr: int, warnings: List[str]) -> Optional[Tuple[int, int, int, int]]:
    data = read_u32(ram, node_addr)
    if data is None or not valid_ptr(len(ram), data, 9):
        warnings.append(f"Warning: 0x33 node at 0x{node_addr:X} has invalid data pointer")
        return None
    ptr = read_u32(ram, data)
    count = read_u16(ram, data + 4)
    aligned = read_u16(ram, data + 6)
    fmt = read_u8(ram, data + 8)
    if ptr is None or count is None or aligned is None or fmt is None:
        warnings.append(f"Warning: 0x33 node at 0x{node_addr:X} truncated")
        return None
    return (mask_ptr(ptr), count, aligned, fmt)


def parse_0x31(ram: bytes, node_addr: int, warnings: List[str]) -> Optional[Tuple[int, int, int]]:
    data = read_u32(ram, node_addr)
    if data is None or not valid_ptr(len(ram), data, 7):
        warnings.append(f"Warning: 0x31 node at 0x{node_addr:X} has invalid data pointer")
        return None
    pairs = read_u32(ram, data)
    cluster = read_u16(ram, data + 4)
    pair_count = read_u8(ram, data + 6)
    if pairs is None or cluster is None or pair_count is None:
        warnings.append(f"Warning: 0x31 node at 0x{node_addr:X} truncated")
        return None
    if not valid_ptr(len(ram), pairs, pair_count * 8):
        warnings.append(f"Warning: 0x31 pairs at 0x{mask_ptr(pairs):X} out of range")
        return None
    return (mask_ptr(pairs), cluster, pair_count)


def parse_i3d_bin(ram: bytes, base_addr: int) -> Optional[ParsedI3DBin]:
    root = base_addr + 0x10
    if not valid_ptr(len(ram), root, 16):
        return None

    model = ParsedI3DBin(base_addr)
    seen = set()

    def track(addr: int, size: int = 16) -> None:
        a = mask_ptr(addr)
        if a + size > model.max_addr:
            model.max_addr = a + size

    def read_node(node_addr: int) -> Optional[Tuple[int, int, int, int, int]]:
        a = mask_ptr(node_addr)
        if not valid_ptr(len(ram), a, 16):
            return None
        data = read_u32(ram, a)
        hdr = read_u32(ram, a + 4)
        kids = read_u32(ram, a + 8)
        name_ptr = read_u32(ram, a + 12)
        if data is None or hdr is None or kids is None or name_ptr is None:
            return None
        typ = (hdr >> 24) & 0x7F
        cnt = hdr & 0xFFFFFF
        if cnt > 4096:
            model.warnings.append(f"Warning: node 0x{a:X} type 0x{typ:02X} has excessive child count {cnt}, skipping")
            return None
        track(a, 16)
        return (data, typ, cnt, kids, name_ptr)

    def walk(node_addr: int, depth: int, cur_mesh: Optional[MeshData],
             cur_clusters: List[int], cur_mat_idx: int, cur_mat_desc: Optional[MaterialData]) -> None:
        a = mask_ptr(node_addr)
        if depth > MAX_TREE_DEPTH or len(seen) >= MAX_TREE_NODES or a in seen:
            return
        node = read_node(a)
        if node is None:
            return
        seen.add(a)
        data, typ, cnt, kids, name_ptr = node

        if typ == 0x2A:
            parent = -1
            if valid_ptr(len(ram), data, 2):
                p = read_s16(ram, data)
                if p is not None:
                    parent = p
                    track(data, 2)
            else:
                model.warnings.append(f"Warning: bone {len(model.bones)} at 0x{a:X} invalid data pointer")
            if parent >= len(model.bones) or parent < -1:
                model.warnings.append(f"Warning: bone {len(model.bones)} invalid parent {parent}, clamping to -1")
                parent = -1
            model.bones.append(parent)

        elif typ == 0x25:
            mname = read_cstr(ram, name_ptr)
            mat = MaterialData(mname)
            model.materials.append(mat)
            cur_mat_desc = mat

        elif typ == 0x26 and cur_mat_desc is not None:
            if valid_ptr(len(ram), data, 32):
                tptr = read_u32(ram, data + 24)
                tid = read_u32(ram, data + 28)
                if tptr is not None:
                    cur_mat_desc.tex_name = read_cstr(ram, tptr)
                if tid is not None:
                    cur_mat_desc.tex_id = tid
                track(data, 32)
            else:
                model.warnings.append(f"Warning: 0x26 node at 0x{a:X} invalid data pointer")

        elif typ == 0x2D:
            mname = read_cstr(ram, name_ptr) or f"mesh_{len(model.meshes)}"
            cur_mesh = MeshData(mname)
            model.meshes.append(cur_mesh)

        elif typ == 0x46 and cur_mesh is not None:
            if valid_ptr(len(ram), data, 18):
                inv_bind_ptr = read_u32(ram, data)
                n_clusters = read_u16(ram, data + 12)
                if inv_bind_ptr is not None and n_clusters is not None and n_clusters < 2048:
                    cur_mesh.cluster_count = n_clusters
                    track(data, 18)
                    for ci in range(n_clusters):
                        m = read_mat4x4(ram, mask_ptr(inv_bind_ptr) + ci * 64)
                        if m is not None:
                            cur_mesh.inverse_binds.append(m)
                            track(mask_ptr(inv_bind_ptr) + ci * 64, 64)
                        else:
                            model.warnings.append(f"Warning: inverseBind[{ci}] out of range in mesh {cur_mesh.name}")
                            cur_mesh.inverse_binds.append(np.eye(4, dtype=np.float64))
            else:
                model.warnings.append(f"Warning: 0x46 node at 0x{a:X} invalid data pointer")

        elif typ == 0x59:
            if valid_ptr(len(ram), data, 12):
                remap_ptr = read_u32(ram, data)
                mesh_idx = read_u16(ram, data + 4)
                cluster_cnt = read_u16(ram, data + 6)
                if remap_ptr is not None and mesh_idx is not None and cluster_cnt is not None and cluster_cnt < 2048:
                    track(data, 12)
                    remap: List[int] = []
                    if valid_ptr(len(ram), remap_ptr, cluster_cnt * 2):
                        track(remap_ptr, cluster_cnt * 2)
                        for ci in range(cluster_cnt):
                            b = read_u16(ram, mask_ptr(remap_ptr) + ci * 2)
                            remap.append(b if b is not None else 0)
                    else:
                        model.warnings.append(f"Warning: 0x59 remap out of range at 0x{a:X}")
                    model.mesh_instances.append(MeshInstanceData(mesh_idx, remap))
            else:
                model.warnings.append(f"Warning: 0x59 node at 0x{a:X} invalid data pointer")

        elif typ == 0x4C:
            if valid_ptr(len(ram), data, 6):
                lst_ptr = read_u32(ram, data)
                cnt_c = read_u8(ram, data + 4)
                if lst_ptr is not None and cnt_c is not None:
                    track(data, 6)
                    new_clusters: List[int] = []
                    if cnt_c > 0 and valid_ptr(len(ram), lst_ptr, cnt_c * 2):
                        track(lst_ptr, cnt_c * 2)
                        for ci in range(cnt_c):
                            val = read_u16(ram, mask_ptr(lst_ptr) + ci * 2)
                            if val is not None:
                                new_clusters.append(val)
                    cur_clusters = new_clusters
            else:
                model.warnings.append(f"Warning: 0x4C node at 0x{a:X} invalid data pointer")

        elif typ == 0x4D:
            if valid_ptr(len(ram), data, 16):
                w12 = read_u32(ram, data + 12)
                if w12 is not None:
                    cur_mat_idx = w12 & 0xFFFF
                    track(data, 16)
            else:
                model.warnings.append(f"Warning: 0x4D node at 0x{a:X} invalid data pointer")

        elif typ == 0x56 and cur_mesh is not None:
            if valid_ptr(len(ram), data, 16):
                chain_a = read_u32(ram, data + 4)
                info = read_u32(ram, data + 8)
                chain_b = read_u32(ram, data + 12)
                if chain_a is not None and info is not None and chain_b is not None:
                    track(data, 16)
                    verts = info >> 8
                    batch = BatchData(cur_mat_idx, list(cur_clusters), mask_ptr(chain_a), verts, mask_ptr(chain_b))
                    if cnt >= 6 and valid_ptr(len(ram), kids, cnt * 16):
                        track(kids, cnt * 16)
                        # [2] = normals (0x33 children)
                        n_node = read_node(mask_ptr(kids) + 2 * 16)
                        if n_node is not None:
                            _, _, n_cnt, n_kids, _ = n_node
                            if n_cnt > 0 and valid_ptr(len(ram), n_kids, n_cnt * 16):
                                for k in range(n_cnt):
                                    c_addr = mask_ptr(n_kids) + k * 16
                                    c_node = read_node(c_addr)
                                    if c_node is not None and c_node[1] == 0x33:
                                        p33 = parse_0x33(ram, c_addr, model.warnings)
                                        if p33 is not None:
                                            batch.norm_0x33.append(p33)
                        # [4] = positions (0x33 children)
                        p_node = read_node(mask_ptr(kids) + 4 * 16)
                        if p_node is not None:
                            _, _, p_cnt, p_kids, _ = p_node
                            if p_cnt > 0 and valid_ptr(len(ram), p_kids, p_cnt * 16):
                                for k in range(p_cnt):
                                    c_addr = mask_ptr(p_kids) + k * 16
                                    c_node = read_node(c_addr)
                                    if c_node is not None and c_node[1] == 0x33:
                                        p33 = parse_0x33(ram, c_addr, model.warnings)
                                        if p33 is not None:
                                            batch.pos_0x33.append(p33)
                        # [5] = weight groups (0x31 children)
                        w_node = read_node(mask_ptr(kids) + 5 * 16)
                        if w_node is not None:
                            _, _, w_cnt, w_kids, _ = w_node
                            if w_cnt > 0 and valid_ptr(len(ram), w_kids, w_cnt * 16):
                                for k in range(w_cnt):
                                    c_addr = mask_ptr(w_kids) + k * 16
                                    c_node = read_node(c_addr)
                                    if c_node is not None and c_node[1] == 0x31:
                                        model.has_0x31 = True
                                        p31 = parse_0x31(ram, c_addr, model.warnings)
                                        if p31 is not None:
                                            batch.weights_0x31.append(p31)
                    cur_mesh.batches.append(batch)
                    return
            else:
                model.warnings.append(f"Warning: 0x56 node at 0x{a:X} invalid data pointer")

        elif typ == 0x31:
            model.has_0x31 = True

        if cnt > 0 and valid_ptr(len(ram), kids, cnt * 16):
            track(kids, cnt * 16)
            base_k = mask_ptr(kids)
            for i in range(cnt):
                walk(base_k + i * 16, depth + 1, cur_mesh, cur_clusters, cur_mat_idx, cur_mat_desc)

    walk(root, 0, None, [], 0, None)
    return model


def find_all_i3d_bins(ram: bytes) -> List[ParsedI3DBin]:
    results: List[ParsedI3DBin] = []
    pos = 0
    while True:
        idx = ram.find(b"I3D_BIN\x00", pos)
        if idx == -1:
            break
        pos = idx + 4
        if (idx % 4) != 0 or idx < MIN_PTR:
            continue
        parsed = parse_i3d_bin(ram, idx)
        if parsed is not None and (parsed.bones or parsed.meshes):
            results.append(parsed)
    return results


class SkipBatchError(Exception):
    pass


def read_0x33_vectors(ram: bytes, entries: List[Tuple[int, int, int, int]],
                      warnings: List[str], label: str) -> Optional[np.ndarray]:
    if not entries:
        return None
    parts: List[np.ndarray] = []
    for ptr, count, aligned, fmt in entries:
        if count == 0:
            continue
        if fmt == 0:
            stride = 16
            if not valid_ptr(len(ram), ptr, count * stride):
                warnings.append(f"Warning: 0x33 buffer at 0x{ptr:X} (count={count}, fmt={fmt}) out of range")
                return None
            raw = np.frombuffer(ram, dtype="<f4", count=count * (stride // 4), offset=ptr).reshape((count, stride // 4))
            parts.append(raw[:, :3].astype(np.float64))
        elif fmt == 1:
            points = aligned
            if points == 0:
                continue
            pkt_bytes = count * 16
            if not valid_ptr(len(ram), ptr, pkt_bytes):
                warnings.append(f"Warning: 0x33 VIF packet at 0x{ptr:X} (count={count}, points={points}, fmt=1) out of range; skipping batch")
                raise SkipBatchError()
            vu = run_vif(ram[ptr : ptr + pkt_bytes])
            base_addr = vu.first_unpack_addr
            if base_addr is None:
                warnings.append(f"Warning: 0x33 VIF packet at 0x{ptr:X} ({label}) had no UNPACK; skipping batch")
                raise SkipBatchError()
            arr = np.empty((points, 3), dtype=np.float64)
            for k in range(points):
                a = base_addr + k
                if a >= 1024 or not vu.valid[a]:
                    warnings.append(f"Warning: 0x33 VIF packet at 0x{ptr:X} ({label}) missing VU entry at 0x{a:X} (point {k}/{points}); skipping batch")
                    raise SkipBatchError()
                arr[k] = vu.data[a][:3].astype(np.float64)
            parts.append(arr)
        else:
            warnings.append(f"Warning: unknown 0x33 format {fmt} for {label}, falling back to chainA")
            return None
    if not parts:
        return np.zeros((0, 3), dtype=np.float64)
    return np.vstack(parts)


def vote_mesh_space(spaces: List[Tuple[int, np.ndarray]]) -> Tuple[np.ndarray, int]:
    """Pick the mesh space most shared bones agree on, from (bone, space) candidates in cluster order."""
    groups: List[List[Tuple[int, np.ndarray]]] = []
    for bone, s in spaces:
        for g in groups:
            if np.abs(s - g[0][1]).max() <= 0.05:
                g.append((bone, s))
                break
        else:
            groups.append([(bone, s)])
    eye = np.eye(4, dtype=np.float64)
    # max() keeps the first group on a full tie, i.e. the lowest cluster index
    best = max(groups, key=lambda g: (len({b for b, _ in g}), any(np.abs(s - eye).max() <= 0.05 for _, s in g)))
    space = best[0][1]
    if np.abs(space - eye).max() <= 0.05:
        space = eye
    return space, len({b for b, _ in best})


def compute_bind_world(
    model: ParsedI3DBin,
    pc: Optional[int],
    gprs: Optional[List[int]],
    ram: bytes,
) -> Tuple[List[np.ndarray], List[int], Optional[List[np.ndarray]]]:
    num_bones = len(model.bones)
    bind_world: List[Optional[np.ndarray]] = [None] * num_bones

    remap_by_mesh: Dict[int, List[int]] = {}
    for mi in model.mesh_instances:
        if mi.mesh_idx not in remap_by_mesh:
            remap_by_mesh[mi.mesh_idx] = mi.remap

    # Each mesh may have its own mesh space: align them to an anchor mesh through shared bones
    clusters_by_mesh: Dict[int, List[Tuple[int, int]]] = {}
    for mesh_idx, mesh in enumerate(model.meshes):
        remap = remap_by_mesh.get(mesh_idx)
        if remap is None:
            continue
        valid = []
        for c in range(min(len(mesh.inverse_binds), len(remap))):
            b = remap[c]
            if not 0 <= b < num_bones:
                continue
            if abs(float(np.linalg.det(mesh.inverse_binds[c]))) > 1e-12:
                valid.append((c, b))
            else:
                model.warnings.append(f"Warning: singular inverseBind for bone {b} in mesh {mesh.name}")
        if valid:
            clusters_by_mesh[mesh_idx] = valid

    # Mesh index -> mesh space, only for meshes not already in model space (read by decode_model_geometry)
    model.mesh_spaces = {}
    todo = sorted(clusters_by_mesh)
    anchor = max(todo, key=lambda k: len(clusters_by_mesh[k])) if todo else None
    while todo:
        shared = {k: len({b for _, b in clusters_by_mesh[k] if bind_world[b] is not None}) for k in todo}
        if anchor is not None:
            mesh_idx, anchor = anchor, None
        else:
            mesh_idx = max(todo, key=lambda k: shared[k])
            if shared[mesh_idx] == 0:
                mesh_idx = todo[0]
                model.warnings.append(
                    f"Warning: mesh {model.meshes[mesh_idx].name} shares no bone with the anchor, using identity space"
                )
        todo.remove(mesh_idx)
        mesh = model.meshes[mesh_idx]
        spaces = [(b, mesh.inverse_binds[c] @ bind_world[b])
                  for c, b in clusters_by_mesh[mesh_idx] if bind_world[b] is not None]
        space = np.eye(4, dtype=np.float64)
        if spaces:
            space, votes = vote_mesh_space(spaces)
            diff = max(float(np.abs(s - space).max()) for _, s in spaces)
            if diff > 0.05:
                model.warnings.append(
                    f"Warning: shared bones disagree on the space of mesh {mesh.name} by {diff:.3f}"
                    f" (chosen by {votes} of {len({b for b, _ in spaces})} bones)"
                )
        if not np.array_equal(space, np.eye(4)):
            model.mesh_spaces[mesh_idx] = space
        for c, b in clusters_by_mesh[mesh_idx]:
            if bind_world[b] is None:
                bind_world[b] = np.linalg.inv(mesh.inverse_binds[c]) @ space

    # Check live pose availability
    pose: Optional[List[np.ndarray]] = None
    if pc == 0x003BA2A0 and gprs is not None and len(gprs) > 10:
        gpr9 = mask_ptr(gprs[9])
        gpr10 = mask_ptr(gprs[10])
        if model.base_addr <= gpr10 <= model.max_addr and valid_ptr(len(ram), gpr9, num_bones * 64):
            cand: List[np.ndarray] = []
            ok = True
            for b in range(num_bones):
                m = read_mat4x4(ram, gpr9 + b * 64)
                if m is None or abs(float(np.linalg.det(m))) <= 1e-12:
                    ok = False
                    break
                cand.append(m)
            if ok:
                pose = cand

    estimated = [b for b in range(num_bones) if bind_world[b] is None]

    if estimated:
        if pose is not None:
            changed = True
            while changed:
                changed = False
                for b in range(num_bones):
                    p = model.bones[b]
                    if bind_world[b] is None and 0 <= p < num_bones and bind_world[p] is not None:
                        bind_world[b] = pose[b] @ np.linalg.inv(pose[p]) @ bind_world[p]
                        changed = True
                for b in range(num_bones):
                    p = model.bones[b]
                    if bind_world[b] is not None and 0 <= p < num_bones and bind_world[p] is None:
                        bind_world[p] = pose[p] @ np.linalg.inv(pose[b]) @ bind_world[b]
                        changed = True

        for b in range(num_bones):
            if bind_world[b] is None:
                p = model.bones[b]
                if 0 <= p < num_bones and bind_world[p] is not None:
                    bind_world[b] = bind_world[p].copy()
                else:
                    bind_world[b] = np.eye(4, dtype=np.float64)

    final_bind = [m if m is not None else np.eye(4, dtype=np.float64) for m in bind_world]
    return final_bind, estimated, pose


def mat3_to_quat(R: np.ndarray) -> List[float]:
    """Convert 3x3 rotation matrix to glTF quaternion [x, y, z, w]."""
    tr = R[0, 0] + R[1, 1] + R[2, 2]
    if tr > 0.0:
        s = math.sqrt(tr + 1.0) * 2.0
        w = 0.25 * s
        x = (R[2, 1] - R[1, 2]) / s
        y = (R[0, 2] - R[2, 0]) / s
        z = (R[1, 0] - R[0, 1]) / s
    elif R[0, 0] > R[1, 1] and R[0, 0] > R[2, 2]:
        s = math.sqrt(1.0 + R[0, 0] - R[1, 1] - R[2, 2]) * 2.0
        w = (R[2, 1] - R[1, 2]) / s
        x = 0.25 * s
        y = (R[0, 1] + R[1, 0]) / s
        z = (R[0, 2] + R[2, 0]) / s
    elif R[1, 1] > R[2, 2]:
        s = math.sqrt(1.0 + R[1, 1] - R[0, 0] - R[2, 2]) * 2.0
        w = (R[0, 2] - R[2, 0]) / s
        x = (R[0, 1] + R[1, 0]) / s
        y = 0.25 * s
        z = (R[1, 2] + R[2, 1]) / s
    else:
        s = math.sqrt(1.0 + R[2, 2] - R[0, 0] - R[1, 1]) * 2.0
        w = (R[1, 0] - R[0, 1]) / s
        x = (R[0, 2] + R[2, 0]) / s
        y = (R[1, 2] + R[2, 1]) / s
        z = 0.25 * s
    norm = math.sqrt(x * x + y * y + z * z + w * w)
    if norm > 0.0:
        x /= norm
        y /= norm
        z /= norm
        w /= norm
    else:
        x, y, z, w = 0.0, 0.0, 0.0, 1.0
    return [float(x), float(y), float(z), float(w)]


def decompose_trs_row_major(local_mat: np.ndarray) -> Tuple[List[float], List[float], List[float]]:
    """Decompose row-vector 4x4 matrix into glTF (translation, rotation_quat, scale)."""
    t = [float(local_mat[3, 0]), float(local_mat[3, 1]), float(local_mat[3, 2])]
    # Column-vector 3x3 is transpose of row-vector 3x3
    A = local_mat[:3, :3].T.copy()
    sx = float(np.linalg.norm(A[:, 0]))
    sy = float(np.linalg.norm(A[:, 1]))
    sz = float(np.linalg.norm(A[:, 2]))
    if float(np.linalg.det(A)) < 0.0:
        sx = -sx
    R = np.eye(3, dtype=np.float64)
    if abs(sx) > 1e-8:
        R[:, 0] = A[:, 0] / sx
    if abs(sy) > 1e-8:
        R[:, 1] = A[:, 1] / sy
    if abs(sz) > 1e-8:
        R[:, 2] = A[:, 2] / sz
    u, _, vt = np.linalg.svd(R)
    R_ortho = u @ vt
    if float(np.linalg.det(R_ortho)) < 0.0:
        u[:, -1] *= -1.0
        R_ortho = u @ vt
    q = mat3_to_quat(R_ortho)
    s = [sx if abs(sx) > 1e-8 else 1.0, sy if abs(sy) > 1e-8 else 1.0, sz if abs(sz) > 1e-8 else 1.0]
    return t, q, s


def build_glb(gltf: dict, bin_data: bytearray) -> bytes:
    while len(bin_data) % 4 != 0:
        bin_data.append(0)
    gltf["buffers"] = [{"byteLength": len(bin_data)}]
    json_bytes = bytearray(json.dumps(gltf, separators=(",", ":")).encode("utf-8"))
    while len(json_bytes) % 4 != 0:
        json_bytes.append(0x20)

    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_data)
    out = bytearray()
    out.extend(struct.pack("<III", 0x46546C67, 2, total_len))
    out.extend(struct.pack("<II", len(json_bytes), 0x4E4F534A))
    out.extend(json_bytes)
    out.extend(struct.pack("<II", len(bin_data), 0x004E4942))
    out.extend(bin_data)
    return bytes(out)


def decode_model_geometry(
    ram: bytes,
    model: ParsedI3DBin,
    bind_world: List[np.ndarray],
) -> Tuple[List[dict], dict]:
    """Decode all meshes and primitives for a model, returning mesh_records and stats."""
    remap_by_mesh: Dict[int, List[int]] = {}
    for mi in model.mesh_instances:
        if mi.mesh_idx not in remap_by_mesh:
            remap_by_mesh[mi.mesh_idx] = mi.remap

    num_bones = len(model.bones)
    stats = {
        "points_raw": 0,
        "points_unique": 0,
        "triangles": 0,
        "skinned_batches": 0,
        "rigid_batches": 0,
        "max_influences": 0,
        "bad_weight_sums": 0,
        "points_no_weights": 0,
        "oor_triangles": 0,
        "rigid_distances": [],  # (mesh_name, bone_idx, dist)
    }

    mesh_records: List[dict] = []

    for mesh_idx, mesh in enumerate(model.meshes):
        remap = remap_by_mesh.get(mesh_idx, [])
        prim_groups: Dict[int, dict] = {}

        space = getattr(model, "mesh_spaces", {}).get(mesh_idx)

        for batch in mesh.batches:
            try:
                pos_arr = read_0x33_vectors(ram, batch.pos_0x33, model.warnings, f"{mesh.name} pos")
                norm_arr = read_0x33_vectors(ram, batch.norm_0x33, model.warnings, f"{mesh.name} norm")
            except SkipBatchError:
                continue
            if pos_arr is None or norm_arr is None:
                dma_a = run_dma(ram, batch.chain_a)
                vu_a = run_vif(bytes(dma_a))
                if pos_arr is None:
                    pos_list = []
                    for k in range(batch.verts):
                        if 0x1DC + k < 1024 and vu_a.valid[0x1DC + k]:
                            pos_list.append(vu_a.data[0x1DC + k][:3].astype(np.float64))
                        else:
                            pos_list.append(np.zeros(3, dtype=np.float64))
                    pos_arr = np.array(pos_list, dtype=np.float64) if pos_list else np.zeros((0, 3), dtype=np.float64)
                if norm_arr is None:
                    norm_list = []
                    for k in range(batch.verts):
                        if 0x22C + k < 1024 and vu_a.valid[0x22C + k]:
                            norm_list.append(vu_a.data[0x22C + k][:3].astype(np.float64))
                        else:
                            norm_list.append(np.array([0.0, 1.0, 0.0], dtype=np.float64))
                    norm_arr = np.array(norm_list, dtype=np.float64) if norm_list else np.zeros((0, 3), dtype=np.float64)

            n_pts = len(pos_arr)
            stats["points_raw"] += n_pts

            # Weights per raw point
            point_weights: List[Dict[int, float]] = [{} for _ in range(n_pts)]
            if batch.weights_0x31:
                stats["skinned_batches"] += 1
                for pairs_ptr, cluster, pair_count in batch.weights_0x31:
                    if cluster >= len(remap):
                        model.warnings.append(f"Warning: cluster {cluster} out of remap range in {mesh.name}")
                        continue
                    bone = remap[cluster]
                    if not (0 <= bone < num_bones):
                        model.warnings.append(f"Warning: remapped bone {bone} out of range in {mesh.name}")
                        continue
                    for p in range(pair_count):
                        byte_off = read_u32(ram, pairs_ptr + p * 8)
                        w = read_f32(ram, pairs_ptr + p * 8 + 4)
                        if byte_off is None or w is None or not math.isfinite(w):
                            continue
                        v_idx = byte_off >> 4
                        if 0 <= v_idx < n_pts and w != 0.0:
                            point_weights[v_idx][bone] = point_weights[v_idx].get(bone, 0.0) + w
                if space is not None:
                    pos_arr = pos_arr @ space[:3, :3] + space[3, :3]
                    norm_arr = norm_arr @ space[:3, :3]
            else:
                stats["rigid_batches"] += 1
                bone = 0
                if batch.cluster_list and batch.cluster_list[0] < len(remap):
                    b = remap[batch.cluster_list[0]]
                    if 0 <= b < num_bones:
                        bone = b
                    else:
                        model.warnings.append(f"Warning: rigid bone {b} out of range in {mesh.name}")
                else:
                    model.warnings.append(f"Warning: rigid batch missing cluster in {mesh.name}")
                for v_idx in range(n_pts):
                    point_weights[v_idx][bone] = 1.0
                if n_pts > 0 and 0 <= bone < num_bones:
                    bw = bind_world[bone]
                    ones = np.ones((n_pts, 1), dtype=np.float64)
                    pos_arr = (np.hstack([pos_arr, ones]) @ bw)[:, :3]
                    if len(norm_arr) > 0:
                        norm_arr = norm_arr @ bw[:3, :3]
                    center = np.mean(pos_arr, axis=0)
                    bone_pos = bw[3, :3]
                    dist = float(np.linalg.norm(center - bone_pos))
                    stats["rigid_distances"].append((mesh.name, bone, dist))

            for v_idx in range(n_pts):
                pw = point_weights[v_idx]
                if not pw:
                    stats["points_no_weights"] += 1
                else:
                    wsum = sum(pw.values())
                    if wsum < 0.999 or wsum > 1.001:
                        stats["bad_weight_sums"] += 1
                if len(pw) > stats["max_influences"]:
                    stats["max_influences"] = len(pw)

            # Decode Chain B triangles
            dma_b = run_dma(ram, batch.chain_b)
            raw_tris = decode_chain_b(bytes(dma_b))

            mat_idx = batch.mat_idx
            if mat_idx not in prim_groups:
                prim_groups[mat_idx] = {
                    "vert_map": {},
                    "positions": [],
                    "normals": [],
                    "uvs": [],
                    "weights": [],
                    "indices": [],
                }
            pg = prim_groups[mat_idx]

            def get_or_add_vert(pt_idx: int, uv: Tuple[float, float], col: Tuple[float, float, float]) -> int:
                key = (id(batch), pt_idx, uv, col)
                existing = pg["vert_map"].get(key)
                if existing is not None:
                    return existing
                idx = len(pg["positions"])
                pg["vert_map"][key] = idx
                pg["positions"].append(pos_arr[pt_idx])
                n_vec = norm_arr[pt_idx] if pt_idx < len(norm_arr) else np.array([0.0, 1.0, 0.0], dtype=np.float64)
                n_len = float(np.linalg.norm(n_vec))
                if n_len > 1e-8:
                    n_vec = n_vec / n_len
                else:
                    n_vec = np.array([0.0, 1.0, 0.0], dtype=np.float64)
                pg["normals"].append(n_vec)
                pg["uvs"].append(uv)
                inf = sorted(point_weights[pt_idx].items(), key=lambda x: -x[1])
                pg["weights"].append(inf)
                return idx

            for (p0, uv0, c0), (p1, uv1, c1), (p2, uv2, c2) in raw_tris:
                if p0 >= n_pts or p1 >= n_pts or p2 >= n_pts:
                    stats["oor_triangles"] += 1
                    continue
                i0 = get_or_add_vert(p0, uv0, c0)
                i1 = get_or_add_vert(p1, uv1, c1)
                i2 = get_or_add_vert(p2, uv2, c2)

                # Flip triangle if face normal opposes sum of vertex normals
                v0, v1, v2 = pg["positions"][i0], pg["positions"][i1], pg["positions"][i2]
                face_n = np.cross(v1 - v0, v2 - v0)
                avg_n = pg["normals"][i0] + pg["normals"][i1] + pg["normals"][i2]
                if float(np.dot(face_n, avg_n)) < 0.0:
                    i1, i2 = i2, i1

                pg["indices"].extend((i0, i1, i2))
                stats["triangles"] += 1

        prims = []
        for mat_idx, pg in prim_groups.items():
            if not pg["indices"]:
                continue
            stats["points_unique"] += len(pg["positions"])
            prims.append({
                "mat_idx": mat_idx,
                "positions": np.array(pg["positions"], dtype=np.float32),
                "normals": np.array(pg["normals"], dtype=np.float32),
                "uvs": np.array(pg["uvs"], dtype=np.float32),
                "weights": pg["weights"],
                "indices": np.array(pg["indices"], dtype=np.uint32),
            })
        mesh_records.append({"name": mesh.name, "primitives": prims})

    return mesh_records, stats


def apply_skin_matrices(
    pos: np.ndarray,
    norm: Optional[np.ndarray],
    weights_list: List[List[Tuple[int, float]]],
    skin_mats: List[np.ndarray],
) -> Tuple[np.ndarray, Optional[np.ndarray]]:
    """Transform positions and optional normals using per-vertex skinning matrices."""
    out_pos = pos.copy()
    out_norm = norm.copy() if norm is not None else None
    for vi, inf in enumerate(weights_list):
        if not inf:
            continue
        M = np.zeros((4, 4), dtype=np.float64)
        for b, w in inf:
            if 0 <= b < len(skin_mats):
                M += w * skin_mats[b]
        p4 = np.array([out_pos[vi, 0], out_pos[vi, 1], out_pos[vi, 2], 1.0], dtype=np.float64) @ M
        out_pos[vi] = p4[:3].astype(np.float32)
        if out_norm is not None:
            n3 = out_norm[vi].astype(np.float64) @ M[:3, :3]
            nlen = float(np.linalg.norm(n3))
            if nlen > 1e-8:
                out_norm[vi] = (n3 / nlen).astype(np.float32)
    return out_pos, out_norm


def format_bbox(min_v: np.ndarray, max_v: np.ndarray) -> str:
    return (
        f"min=({min_v[0]:.4f}, {min_v[1]:.4f}, {min_v[2]:.4f}) "
        f"max=({max_v[0]:.4f}, {max_v[1]:.4f}, {max_v[2]:.4f})"
    )


def sanitize_material_name(name: str, base_addr: int) -> str:
    """Strip known prefixes and non-[A-Za-z0-9_-] characters from a material name."""
    if not name:
        return f"model_0x{base_addr:08X}"
    prefixes = ("sortOff__", "sortOn__", "CullingOFF__")
    changed = True
    while changed:
        changed = False
        for p in prefixes:
            if name.startswith(p):
                name = name[len(p):]
                changed = True
    safe = "".join(c for c in name if c.isalnum() or c in "_-")
    return safe if safe else f"model_0x{base_addr:08X}"


def export_glb(
    out_path: str,
    model: ParsedI3DBin,
    mesh_records: List[dict],
    bind_world: List[np.ndarray],
    pose: Optional[List[np.ndarray]],
    baked_pose: bool = False,
) -> None:
    bin_data = bytearray()
    buffer_views: List[dict] = []
    accessors: List[dict] = []

    def add_buffer_view(raw_bytes: bytes, target: Optional[int] = None) -> int:
        while len(bin_data) % 4 != 0:
            bin_data.append(0)
        bv = {"buffer": 0, "byteOffset": len(bin_data), "byteLength": len(raw_bytes)}
        if target is not None:
            bv["target"] = target
        bin_data.extend(raw_bytes)
        idx = len(buffer_views)
        buffer_views.append(bv)
        return idx

    def add_accessor(bv_idx: int, comp_type: int, count: int, acc_type: str,
                     min_v: Optional[List[float]] = None, max_v: Optional[List[float]] = None) -> int:
        acc = {
            "bufferView": bv_idx,
            "componentType": comp_type,
            "count": count,
            "type": acc_type,
        }
        if min_v is not None:
            acc["min"] = min_v
        if max_v is not None:
            acc["max"] = max_v
        idx = len(accessors)
        accessors.append(acc)
        return idx

    # Materials
    gltf_materials: List[dict] = []
    for mat in model.materials:
        gltf_materials.append({
            "name": mat.name or "material",
            "doubleSided": True,
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0,
            },
            "extras": {
                "materialName": mat.name,
                "textureName": mat.tex_name,
                "textureId": mat.tex_id,
            },
        })
    default_mat_idx = None

    def get_mat_idx(m_idx: int) -> int:
        nonlocal default_mat_idx
        if 0 <= m_idx < len(gltf_materials):
            return m_idx
        if default_mat_idx is None:
            default_mat_idx = len(gltf_materials)
            gltf_materials.append({
                "name": "default",
                "doubleSided": True,
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0,
                },
                "extras": {"materialName": "default", "textureName": "", "textureId": 0},
            })
        return default_mat_idx

    # Precompute skinning delta matrices if baking pose
    skin_mats: Optional[List[np.ndarray]] = None
    if baked_pose and pose is not None:
        skin_mats = [np.linalg.inv(bind_world[b]) @ pose[b] for b in range(len(model.bones))]

    gltf_meshes: List[dict] = []
    mesh_indices_for_nodes: List[int] = []

    for mrec in mesh_records:
        gltf_prims: List[dict] = []
        for prim in mrec["primitives"]:
            pos = prim["positions"].copy()
            norm = prim["normals"].copy()
            uv = prim["uvs"]
            weights_list = prim["weights"]
            indices = prim["indices"]

            if baked_pose and skin_mats is not None:
                pos, norm = apply_skin_matrices(pos, norm, weights_list, skin_mats)

            vcount = len(pos)
            pos_min = pos.min(axis=0).astype(float).tolist()
            pos_max = pos.max(axis=0).astype(float).tolist()

            bv_pos = add_buffer_view(pos.astype("<f4").tobytes(), 34962)
            acc_pos = add_accessor(bv_pos, 5126, vcount, "VEC3", pos_min, pos_max)

            bv_norm = add_buffer_view(norm.astype("<f4").tobytes(), 34962)
            acc_norm = add_accessor(bv_norm, 5126, vcount, "VEC3")

            bv_uv = add_buffer_view(uv.astype("<f4").tobytes(), 34962)
            acc_uv = add_accessor(bv_uv, 5126, vcount, "VEC2")

            attrs = {
                "POSITION": acc_pos,
                "NORMAL": acc_norm,
                "TEXCOORD_0": acc_uv,
            }

            if not baked_pose and model.bones:
                max_inf = max((len(inf) for inf in weights_list), default=1)
                num_sets = max(1, (max_inf + 3) // 4)
                for s_idx in range(num_sets):
                    j_arr = np.zeros((vcount, 4), dtype="<u2")
                    w_arr = np.zeros((vcount, 4), dtype="<f4")
                    for vi, inf in enumerate(weights_list):
                        slice_inf = inf[s_idx * 4 : s_idx * 4 + 4]
                        for k, (b, w) in enumerate(slice_inf):
                            j_arr[vi, k] = b
                            w_arr[vi, k] = w
                    bv_j = add_buffer_view(j_arr.tobytes(), 34962)
                    acc_j = add_accessor(bv_j, 5123, vcount, "VEC4")
                    bv_w = add_buffer_view(w_arr.tobytes(), 34962)
                    acc_w = add_accessor(bv_w, 5126, vcount, "VEC4")
                    attrs[f"JOINTS_{s_idx}"] = acc_j
                    attrs[f"WEIGHTS_{s_idx}"] = acc_w

            max_idx = int(indices.max()) if len(indices) > 0 else 0
            if max_idx < 65535:
                idx_bytes = indices.astype("<u2").tobytes()
                idx_ctype = 5123
            else:
                idx_bytes = indices.astype("<u4").tobytes()
                idx_ctype = 5125
            bv_idx = add_buffer_view(idx_bytes, 34963)
            acc_idx = add_accessor(bv_idx, idx_ctype, len(indices), "SCALAR")

            gltf_prims.append({
                "attributes": attrs,
                "indices": acc_idx,
                "material": get_mat_idx(prim["mat_idx"]),
            })

        if gltf_prims:
            mesh_indices_for_nodes.append(len(gltf_meshes))
            gltf_meshes.append({"name": mrec["name"], "primitives": gltf_prims})

    nodes: List[dict] = []
    scene_nodes: List[int] = []
    skins: List[dict] = []

    if not baked_pose and model.bones:
        num_bones = len(model.bones)
        bone_children: List[List[int]] = [[] for _ in range(num_bones)]
        root_bones: List[int] = []
        for b, p in enumerate(model.bones):
            if 0 <= p < num_bones:
                bone_children[p].append(b)
            else:
                root_bones.append(b)

        for b in range(num_bones):
            p = model.bones[b]
            if 0 <= p < num_bones:
                local_m = bind_world[b] @ np.linalg.inv(bind_world[p])
            else:
                local_m = bind_world[b]
            t, q, s = decompose_trs_row_major(local_m)
            node_dict: dict = {
                "name": f"bone_{b:02d}",
                "translation": t,
                "rotation": q,
                "scale": s,
            }
            if bone_children[b]:
                node_dict["children"] = bone_children[b]
            nodes.append(node_dict)

        scene_nodes.extend(root_bones)

        inv_binds_flat = np.array([np.linalg.inv(m).astype("<f4") for m in bind_world], dtype="<f4")
        bv_ibm = add_buffer_view(inv_binds_flat.tobytes(), None)
        acc_ibm = add_accessor(bv_ibm, 5126, num_bones, "MAT4")
        skins.append({
            "inverseBindMatrices": acc_ibm,
            "joints": list(range(num_bones)),
        })

    for m_idx in mesh_indices_for_nodes:
        node_dict = {"name": gltf_meshes[m_idx]["name"], "mesh": m_idx}
        if not baked_pose and skins:
            node_dict["skin"] = 0
        scene_nodes.append(len(nodes))
        nodes.append(node_dict)

    gltf: dict = {
        "asset": {"version": "2.0", "generator": "ApeEscape3_Recomp export_model.py"},
        "scene": 0,
        "scenes": [{"nodes": scene_nodes}],
        "nodes": nodes,
        "meshes": gltf_meshes,
        "materials": gltf_materials,
        "accessors": accessors,
        "bufferViews": buffer_views,
    }
    if skins:
        gltf["skins"] = skins

    os.makedirs(os.path.dirname(os.path.abspath(out_path)), exist_ok=True)
    with open(out_path, "wb") as f:
        f.write(build_glb(gltf, bin_data))


def export_obj(out_path: str, model: ParsedI3DBin, mesh_records: List[dict]) -> None:
    os.makedirs(os.path.dirname(os.path.abspath(out_path)), exist_ok=True)
    v_off = 1
    vt_off = 1
    vn_off = 1
    with open(out_path, "w", encoding="utf-8") as f:
        f.write("# Exported by export_model.py (bind pose)\n")
        for mrec in mesh_records:
            f.write(f"g {mrec['name']}\n")
            for prim in mrec["primitives"]:
                mat_idx = prim["mat_idx"]
                mat_name = model.materials[mat_idx].name if 0 <= mat_idx < len(model.materials) else "default"
                f.write(f"usemtl {mat_name or 'default'}\n")
                pos = prim["positions"]
                uv = prim["uvs"]
                norm = prim["normals"]
                for p in pos:
                    f.write(f"v {p[0]:.6f} {p[1]:.6f} {p[2]:.6f}\n")
                for t in uv:
                    f.write(f"vt {t[0]:.6f} {t[1]:.6f}\n")
                for n in norm:
                    f.write(f"vn {n[0]:.6f} {n[1]:.6f} {n[2]:.6f}\n")
                idx = prim["indices"]
                for i in range(0, len(idx), 3):
                    a = int(idx[i])
                    b = int(idx[i + 1])
                    c = int(idx[i + 2])
                    f.write(
                        f"f {a + v_off}/{a + vt_off}/{a + vn_off} "
                        f"{b + v_off}/{b + vt_off}/{b + vn_off} "
                        f"{c + v_off}/{c + vt_off}/{c + vn_off}\n"
                    )
                n_v = len(pos)
                v_off += n_v
                vt_off += n_v
                vn_off += n_v


def count_model_batches_and_tris(ram: bytes, model: ParsedI3DBin) -> Tuple[int, int]:
    batches = 0
    tris = 0
    for mesh in model.meshes:
        batches += len(mesh.batches)
        for batch in mesh.batches:
            dma_b = run_dma(ram, batch.chain_b)
            tris += len(decode_chain_b(bytes(dma_b)))
    return batches, tris


def model_signature(model: ParsedI3DBin) -> tuple:
    return (
        tuple(m.name for m in model.materials),
        len(model.bones),
        len(model.meshes),
        sum(len(m.batches) for m in model.meshes),
    )


def main() -> int:
    parser = argparse.ArgumentParser(description="Export I3D_BIN character models from RAM/capture to glTF.")
    parser.add_argument("input", help="Capture file (AE3CAP1/AE3CAP2) or 32 MB raw RAM dump")
    parser.add_argument("--list", action="store_true", help="List all skinned I3D_BIN models in memory")
    parser.add_argument("--verbose", action="store_true", help="Print rigid part distances when using --list")
    parser.add_argument("--model", help="RAM address (hex/dec) or material name substring")
    parser.add_argument("--out", help="Output .glb path (default: logs/models/<name>.glb)")
    parser.add_argument("--pose", action="store_true", help="Also write posed <name>_posed.glb when pose is available")
    parser.add_argument("--obj", action="store_true", help="Also write bind-pose .obj")
    args = parser.parse_args()

    ram, pc, gprs = load_input(args.input)
    models = find_all_i3d_bins(ram)

    if args.list:
        skinned = [m for m in models if m.has_0x31]
        for m in skinned:
            first_mat = m.materials[0].name if m.materials else "<none>"
            b_cnt, t_cnt = count_model_batches_and_tris(ram, m)
            print(f"0x{m.base_addr:08X}  mat={first_mat}  bones={len(m.bones)}  batches={b_cnt}  tris={t_cnt}")
            if args.verbose:
                bind_world, _, _ = compute_bind_world(m, pc, gprs, ram)
                _, stats = decode_model_geometry(ram, m, bind_world)
                for mname, bone_idx, dist in stats["rigid_distances"]:
                    print(f"  rigid part {mname} -> bone {bone_idx} distance={dist:.4f}")
        return 0

    if not args.model:
        parser.error("Must specify --list or --model ADDR_OR_NAME")

    target: Optional[ParsedI3DBin] = None
    try:
        addr = mask_ptr(int(args.model, 0))
        for m in models:
            if m.base_addr == addr:
                target = m
                break
        if target is None:
            parsed = parse_i3d_bin(ram, addr)
            if parsed is not None:
                target = parsed
            else:
                print(f"Error: no valid I3D_BIN at 0x{addr:08X}", file=sys.stderr)
                return 1
    except ValueError:
        query = args.model
        matches = [m for m in models if any(query in mat.name for mat in m.materials)]
        if not matches:
            print(f"Error: no I3D_BIN with material containing {query!r}", file=sys.stderr)
            return 1
        if len(matches) > 1:
            sigs = {model_signature(m) for m in matches}
            if len(sigs) == 1:
                print(f"Note: found {len(matches)} copies of the same model in memory; using first at 0x{matches[0].base_addr:08X}")
                target = matches[0]
            else:
                print(f"Multiple different models match {query!r}:")
                for m in matches:
                    first_mat = m.materials[0].name if m.materials else "<none>"
                    b_cnt, t_cnt = count_model_batches_and_tris(ram, m)
                    print(f"  0x{m.base_addr:08X}  mat={first_mat}  bones={len(m.bones)}  batches={b_cnt}  tris={t_cnt}")
                return 1
        else:
            target = matches[0]

    printed_warnings = 0
    for w in target.warnings:
        print(w)
    printed_warnings = len(target.warnings)

    bind_world, estimated, pose = compute_bind_world(target, pc, gprs, ram)
    print(f"Estimated bones: {estimated if estimated else 'none'}")

    mesh_records, stats = decode_model_geometry(ram, target, bind_world)
    for w in target.warnings[printed_warnings:]:
        print(w)

    raw_mat_name = target.materials[0].name if target.materials else ""
    safe_name = sanitize_material_name(raw_mat_name, target.base_addr)
    out_glb = args.out if args.out else os.path.join("logs", "models", f"{safe_name}.glb")
    stem, _ = os.path.splitext(out_glb)

    export_glb(out_glb, target, mesh_records, bind_world, pose, baked_pose=False)
    print(f"Wrote {out_glb}")

    if args.pose:
        if pose is not None:
            posed_glb = f"{stem}_posed.glb"
            export_glb(posed_glb, target, mesh_records, bind_world, pose, baked_pose=True)
            print(f"Wrote {posed_glb}")
        else:
            print("Note: --pose requested, but no live pose available in this input.")

    if args.obj:
        out_obj = f"{stem}.obj"
        export_obj(out_obj, target, mesh_records)
        print(f"Wrote {out_obj}")

    # Self checks
    total_batches = stats["skinned_batches"] + stats["rigid_batches"]
    clusters_first = target.meshes[0].cluster_count if target.meshes else 0
    total_clusters = sum(m.cluster_count for m in target.meshes)
    mats_with_tex = sum(1 for m in target.materials if m.tex_name)

    max_bone_diff = "N/A (no pose)"
    if pose is not None and target.bones:
        diffs = []
        for b, p in enumerate(target.bones):
            if 0 <= p < len(target.bones):
                blen = float(np.linalg.norm(bind_world[b][3, :3] - bind_world[p][3, :3]))
                plen = float(np.linalg.norm(pose[b][3, :3] - pose[p][3, :3]))
                diffs.append(abs(blen - plen))
        max_bone_diff = f"{max(diffs):.6f}" if diffs else "0.0"

    all_bind_pos = [prim["positions"] for mrec in mesh_records for prim in mrec["primitives"] if len(prim["positions"]) > 0]
    if all_bind_pos:
        bind_pts = np.vstack(all_bind_pos).astype(np.float64)
        bind_bbox_str = format_bbox(bind_pts.min(axis=0), bind_pts.max(axis=0))
    else:
        bind_pts = np.zeros((0, 3), dtype=np.float64)
        bind_bbox_str = "N/A (no points)"

    posed_bbox_str = "N/A (no pose)"
    if pose is not None:
        if len(bind_pts) > 0:
            skin_mats = [np.linalg.inv(bind_world[b]) @ pose[b] for b in range(len(target.bones))]
            all_posed_pos = []
            for mrec in mesh_records:
                for prim in mrec["primitives"]:
                    if len(prim["positions"]) > 0:
                        p_pos, _ = apply_skin_matrices(prim["positions"], None, prim["weights"], skin_mats)
                        all_posed_pos.append(p_pos)
            posed_pts = np.vstack(all_posed_pos).astype(np.float64)
            posed_bbox_str = format_bbox(posed_pts.min(axis=0), posed_pts.max(axis=0))
        else:
            posed_bbox_str = "N/A (no points)"

    far_points_str = "N/A (no points)"
    if len(bind_pts) > 0:
        if target.bones:
            skel_pts = np.array([bw[3, :3] for bw in bind_world], dtype=np.float64)
            skel_min = skel_pts.min(axis=0)
            skel_max = skel_pts.max(axis=0)
            skel_center = 0.5 * (skel_min + skel_max)
            skel_diag = float(np.linalg.norm(skel_max - skel_min))
            far_count = int(np.sum(np.linalg.norm(bind_pts - skel_center, axis=1) > 1.5 * skel_diag))
            far_points_str = str(far_count)
        else:
            far_points_str = "N/A (no bones)"

    print("=== Self Checks ===")
    print(f"Points: {stats['points_unique']} unique glTF ({stats['points_raw']} raw)")
    print(f"Triangles: {stats['triangles']}")
    print(f"Bones: {len(target.bones)}")
    print(f"Meshes: {len(target.meshes)}")
    print(f"Clusters: {clusters_first} in first mesh ({total_clusters} total)")
    print(f"Batches: {total_batches} (skinned: {stats['skinned_batches']}, rigid: {stats['rigid_batches']})")
    print(f"Materials: {len(target.materials)} ({mats_with_tex} with texture names)")
    print(f"Max influences: {stats['max_influences']}")
    print(f"Weight sums outside 0.999..1.001: {stats['bad_weight_sums']}")
    print(f"Points without weights: {stats['points_no_weights']}")
    print(f"Triangles with point number out of range: {stats['oor_triangles']}")
    print(f"Bone length difference bind vs pose (max): {max_bone_diff}")
    print(f"Bounding box (bind): {bind_bbox_str}")
    print(f"Bounding box (posed): {posed_bbox_str}")
    print(f"Points > 1.5x skeleton bbox diagonal from centre: {far_points_str}")

    return 0


if __name__ == "__main__":
    sys.exit(main())
