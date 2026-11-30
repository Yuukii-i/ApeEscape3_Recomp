Task GR3b

Fixed `C2065: 'levelOk': undeclared identifier` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc` (`// FEAT-GRASS3`):
- Moved `bool levelOk = false;` to the enclosing `ptrValid` scope (line 2330), set `levelOk = true;` on valid hit (line 2397) and `levelOk = slopeOk && heightOk;` when `stayLevel` applies (line 2409). Plant adds only when `levelOk`, while sculpt tools and erase are not blocked by it.

FEAT-GRASS3 variable scope check in `rd_enhance_vk.inc`:
- `s_refY`: declared line 2328, last used line 2504 (enclosing `ptrValid` scope covers all uses).
- `s_hasRefY`: declared line 2329, last used line 2504 (enclosing `ptrValid` scope covers all uses).
- `levelOk`: declared line 2330, last used line 2497 (enclosing `ptrValid` scope covers preview lines 2416/2421 and painting line 2497).
- `cosMax`: declared line 2400, last used line 2402 (inner `stayLevel` block).
- `slopeOk`: declared line 2402, last used line 2409 (inner `stayLevel` block).
- `heightOk`: declared line 2408, last used line 2409 (inner `stayLevel` block).

Files touched:
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`

STATUS: DONE
