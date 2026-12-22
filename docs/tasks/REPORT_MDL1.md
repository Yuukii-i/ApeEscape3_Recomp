Task MDL1

Implemented [tools/export_model.py](file:///C:/ApeEscape3_Recomp/tools/export_model.py) in Python 3 using only `numpy` and the standard library, with no game code changes.

## What was implemented
- **Input loading (`load_input`)**: Supports `AE3CAP1` / `AE3CAP2` capture files (extracting `pc`, 32-bit low words of the 32 GPRs from `ctx` at `16 + 16*i`, and 32 MB RAM after the `0x4000` scratchpad) as well as raw 32 MB RAM dumps.
- **I3D_BIN tree parser (`parse_i3d_bin`, `find_all_i3d_bins`)**: Scans RAM for `I3D_BIN` headers and traverses nodes (`0x2A` bones, `0x2D` meshes, `0x46` inverseBind matrices, `0x59` mesh instances/remaps, `0x4C` cluster lists, `0x4D` material groups, `0x56` batches, `0x33` positions/normals with format 0/1 and chain A fallback, `0x31` skin weight groups, `0x25`/`0x26` materials/textures) with pointer and count range checks and one-line warnings on malformed parts.
- **DMA & VIF Chain B decoder (`run_dma`, `vif_vecs`, `run_vif`, `decode_chain_b`)**: Ported from [rd_scenery_decode.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp) preserving filling writes, `STMASK`/`STROW`/`STCOL`, and trailing zero-entry trimming, decoding per-MSCAL `V2-16` at `0x03`, `V3-32` at `0x17`, and `V2-32` at `0x2B` into unique `(point, uv, colour)` vertices.
- **Skeleton, skinning, glTF & OBJ export (`compute_bind_world`, `decompose_trs_row_major`, `export_glb`, `export_obj`)**:
  - Computes bind world matrices from `inverse(inverseBind[cluster])` with `0x59` remap, estimating unclustered bones from live pose (`pc == 0x003BA2A0`, `GPR 10` inside model, `GPR 9` pose array) or parent/identity fallback.
  - Writes matrix-free TRS joint nodes (`bone_00..`), single skin with `inverseBindMatrices`, `JOINTS_0`/`WEIGHTS_0` (plus `JOINTS_1`/`WEIGHTS_1` etc. when > 4 influences), normalized normals, winding correction against vertex normals, `doubleSided: true` materials with `extras`, and 4-byte aligned `.glb` chunks.
  - Supports `--list` (including rigid-part-to-bone distances), `--model ADDR_OR_NAME` (handling duplicate copies vs. distinct matches), `--out`, `--pose` (`<name>_posed.glb`), and `--obj` (`<name>.obj`).
- **Self checks**: Prints vertex, triangle, bone, mesh, cluster, skinned/rigid batch, material/texture, max influences, weight sum, missing weight, out-of-range triangle, and max bind-vs-pose bone length difference counts.

## What could not be verified
- Because terminal commands are blocked in this run, `tools/export_model.py` could not be executed against a capture or raw RAM dump to verify runtime behaviour, `.glb`/`.obj` output validity, or the expected counts for `sortOff__pl_b_arm01` (88 bones, 54 clusters in first mesh, 6 meshes, 69 batches, 16 materials).

STATUS: DONE
