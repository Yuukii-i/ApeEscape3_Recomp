Task MDL1b

Updated `tools/export_model.py` using file tools only (no terminal commands or script execution):

1. **0x33 format 1 VIF decoding**:
   - Updated `VuMem` and `run_vif` to record `first_unpack_addr` on the first UNPACK command (`cmd >= 0x60`).
   - Updated `read_0x33_vectors` for `fmt == 1` to treat `count` as quadwords (`count * 16` bytes) and `aligned` (second u16) as the point count, run `run_vif` with fresh `VuMem` and mask/row/col state per packet, and read `points` xyz entries from `first_unpack_addr + k`.
   - Added `SkipBatchError` so missing/unwritten VU entries or out-of-range format-1 packets warn and skip the batch in `decode_model_geometry`.
2. **Point counts**:
   - Format-1 `read_0x33_vectors` returns the exact `points` count for positions and normals, so downstream `n_pts`, weight range checks, normal lookups, and out-of-range triangle validation use the true point count.
3. **Rigid batches**:
   - In `decode_model_geometry`, rigid batch positions and normals are transformed from bone space to bind-pose model space using `bind_world[bone]` (from 0x4C cluster list + 0x59 remap), with weight `1.0` on `bone`.
   - `export_glb(..., baked_pose=True)` applies `inv(bind_world[bone]) @ pose[bone]` to those bind-pose positions/normals, which evaluates to `pose[bone]` directly on the bone-space geometry.
4. **Default output name**:
   - Added `sanitize_material_name` to strip `sortOff__`, `sortOn__`, and `CullingOFF__` prefixes and remove any character not in `[A-Za-z0-9_-]` (falling back to `model_0x<addr>` if empty).
5. **`--list` / `--verbose`**:
   - Added `--verbose` CLI flag; `--list` now computes and prints rigid part-to-bone distances in model space only when `--verbose` is passed.
6. **New self checks**:
   - Added bind-pose bounding box, posed-mesh bounding box (sharing `apply_skin_matrices` with `export_glb`), and count of bind-pose points further than `1.5 * skeleton_bbox_diagonal` from the skeleton bounding-box centre.

STATUS: DONE
