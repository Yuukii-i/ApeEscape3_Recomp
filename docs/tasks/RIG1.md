# Task RIG1: tool that puts the game's skeleton into an unrigged character model. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, running python, git or checking either.**

## Deliverable: one new file tools/rig_model.py (Python 3, numpy + standard library; Pillow optional, only for --preview). No game code changes.
    python tools/rig_model.py MODEL.obj --skeleton PLAYER.glb [--out FILE.glb] [--config FILE.json] [--preview] [--pose-from CAPTURE.bin]
PLAYER.glb comes from tools/export_model.py. Working prototype with the same method: logs/mdl_tools/rig1.py (reads the glb), rig2.py (weights, posing), objcheck.py (OBJ/MTL reader, textured preview), glbcheck.py (glb reader).
Read them first and reuse their logic; they gave good results on two models. Write clean code, do not exec() other files.

## Method
1. Read OBJ + MTL (v, vt, vn, usemtl, map_Kd, faces with more than 3 corners, negative indices). Missing texture: warn, plain material.
2. Align: the source faces +Z with arms out, +Y up. Offset in y (and scale only if the arm span differs by more than 15 %) so that the soles and the arm height match the player's best. Print both. --config can override scale and offset.
3. Weights: area-weighted samples on the player's triangles, nearest samples with a normal penalty and a penalty for crossing the left/right middle below the hips, as in rig2.py. Player materials to ignore are patterns in the config
   (defaults: uniform, hair2, goggle, mecha), never fixed in the code path.
4. Head rule: vertices above the neck AND within the head's width go 100 % to the head bone. Find the head bone and neck height from the player's data (bone with the largest share of the face materials; config can override).
   The prototype used height only, so Jimmy's wrist gadget followed the head. Small separate parts (connected components, after merging equal positions) that lie near an arm must follow ONE bone as a rigid piece: the bone with the
   largest summed weight over the component. Apply this to every component smaller than 3 % of the triangles that is not on the head.
5. Two smoothing passes over mesh neighbours (merged positions, so seams stay closed), at most 4 influences, normalised, vertices at the same position get identical weights.
6. Output .glb: same 88 nodes, names, hierarchy and inverse bind matrices as the player file (copy them, same joint order), one mesh, one primitive per material, POSITION, NORMAL (from the OBJ if present, else smooth normals over
   merged positions with a 60 degree edge limit), TEXCOORD_0 (glTF v = 1 - OBJ v), JOINTS_0, WEIGHTS_0, textures embedded as PNG bytes, nearest/linear filter default, alphaMode MASK if a texture has alpha below 128, doubleSided.
7. --preview: PNG with front and side view of the bind pose. With --pose-from (AE3CAP1/2 capture whose pc is 0x003BA2A0): also the posed view. Skinning matrix = inverseBind * pose[bone], row vectors; pose array = GPR 9 of the capture.
8. Printed checks: triangles, vertices, offset/scale, distance to the player surface (median, 95 %, max), vertices without weights, weight sums, rigid small parts with their bone, and with a pose the edge stretch (99 %, max, edges over 2x).
Nothing hardcoded for one model: counts, names and bone numbers come from the files or the config.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game or the script, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task RIG1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK RIG1 FINISHED ===` (or `=== TASK RIG1 BLOCKED ===`) on its own line.
