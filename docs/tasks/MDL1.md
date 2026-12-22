# Task MDL1: export a character (mesh, bones, weights, UVs) from a memory capture to glTF. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, running python, git or checking either.**

## Deliverable: one new file tools/export_model.py (Python 3, only numpy + standard library). No game code changes.
    python tools/export_model.py INPUT --list
    python tools/export_model.py INPUT --model ADDR_OR_NAME [--out FILE.glb] [--pose] [--obj]
INPUT: capture file (magic AE3CAP1 or AE3CAP2: 8 bytes magic, u32 pc, u32 ctxSize, ctx, 0x4000 scratchpad, then 32 MB RAM; GPR i low word at 16+16*i) or a raw file of exactly 32 MB. Default output logs/models/<name>.glb.
Nothing may be hardcoded for one character: no addresses, names or fixed counts. Every pointer and count is range checked; a bad part is skipped with a one-line warning, never a crash.

## Format (checked on real captures; all little endian, pointers are RAM offsets & 0x1ffffff)
- Model file: magic "I3D_BIN", tree root at file+0x10. Node, 16 bytes: u32 data, u32 (type<<24 | childCount) with type & 0x7f, u32 children (array, stride 16), u32 name (C string, may be empty).
- 0x2A = bone, in array order = bone index. data -> s16 parent index (-1 = root; parent index is always lower than own).
- 0x2D = mesh (named). Child 0x46: data -> {u32 inverseBind, u32 otherMats, u32 boxes, u16 n, u16 n, u16 n}; inverseBind = n float 4x4, row vectors (v*M, translation in the last row). n = cluster count.
- 0x59 = mesh instance: data -> {u32 remap, u16 meshIndex, u16 clusterCount, u32 1}; remap = u16 bone index per cluster. meshIndex counts the 0x2D nodes in order.
- Below a mesh: 0x4C = cluster list: data -> {u32 list, u8 count, u8 kind}; list = u16 cluster indices. Below it 0x4D = material group: material index = u32 at data+12, & 0xffff, counting the 0x25 nodes in order.
- 0x25 = material (named). Its 0x26 child: data+24 -> texture name pointer, data+28 = texture id.
- 0x56 = batch, below a 0x4D: data -> {u32, u32 chainA, u32 (verts<<8 | flag), u32 chainB}; six children:
  [0] triangles and UVs, use chainB; [2] its children (0x33) = normals; [4] its children (0x33) = positions; [5] its children (0x31) = weight groups, none for a rigid batch.
  0x33: data -> {u32 ptr, u16 count, u16 alignedCount, u8 format}: format 0 = 16-byte xyzw, format 1 = 12-byte xyz. Any other format: warn and take the points from chainA.
  0x31: data -> {u32 pairs, u16 cluster, u8 pairCount}; pair = {u32 byteOffset, float weight}; vertex = byteOffset >> 4. Weights of one vertex add up to 1.
- Chain B: port runDma, vifVecs, runVif and the triangle rules from PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery_decode.cpp (that decoder works; keep its fill-write, STMASK/STROW and zero-padding handling), and read
  docs/ENH_LEVEL_DATA.md. Per MSCAL: V2-16 at VU address 3 = (point | 0x8000 = no triangle, flags), V3-32 at 0x17, V2-32 at 0x2B. Triangle = entries j-2, j-1, j. UV = the two floats at 0x2B (look in the decoder for how it
  labels 0x17 and 0x2B and follow it). UVs belong to strip entries, so glTF vertices are unique (point, uv, colour) combinations.
- Rigid batch: all its points follow the cluster of its 0x4C list with weight 1. [INFERRED: points are in the same model space as skinned ones.] --list prints how far each rigid part lies from its bone, to verify this.

## glTF rules
1. Bind world matrix of a bone = inverse(inverseBind[cluster]) with remap. Bones without a cluster: use the live pose if available (pose array = GPR 9 of a capture whose pc is 0x003BA2A0 and whose GPR 10 is inside this model file;
   one 4x4 per bone, row vectors): child = pose[child] * inverse(pose[parent]) * bindWorld[parent], and upwards parent = pose[parent] * inverse(pose[child]) * bindWorld[child]; repeat until nothing changes. Without a pose: parent
   matrix, or identity. Print which bones were estimated.
2. Row-vector matrices in row-major order have the same 16 floats as glTF's column-major matrices: write them as they are. Node local = bindWorld[child] * inverse(bindWorld[parent]). Write nodes as matrix-free TRS.
3. One skin with ALL bones as joints, named bone_00..; inverseBindMatrices = inverse(bindWorld). Multiple roots or meshes are fine. JOINTS_0/WEIGHTS_0, plus JOINTS_1/WEIGHTS_1 if a vertex has more than 4 influences; never drop one silently.
4. One mesh per 0x2D, one primitive per material. Material name and texture name go into the material name and extras, doubleSided true. Normals normalised. Flip a triangle when its face normal points against the sum of its vertex normals.
5. Valid .glb: 4-byte aligned chunks, accessor min/max for POSITION, correct componentType and target, and no unused accessors.
6. --pose writes the posed mesh (baked, no skin) to a second file <name>_posed.glb when a pose is available. --obj also writes a plain .obj of the bind pose.

## Self checks, printed at the end of every export
Points, triangles, bones, clusters, batches (skinned / rigid), materials with texture names, max influences, weight sums outside 0.999..1.001, points without weights, triangles with a point number out of range, bone length
difference bind vs pose (max), left/right symmetry not needed. Expected for the model with material sortOff__pl_b_arm01: 88 bones, 54 clusters in the first mesh, 6 meshes, 69 batches, 16 materials.
--list prints one line per I3D_BIN with at least one 0x31 node: address, first material name, bones, batches, triangles.
--model with a name matches any material name containing the text; several matches: print them and stop. Multiple copies of the same file in memory: take the first and say so.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game or the script, DO NOT use pcsx2, DO NOT commit. In the report list what you could not verify.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MDL1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MDL1 FINISHED ===` (or `=== TASK MDL1 BLOCKED ===`) on its own line.
