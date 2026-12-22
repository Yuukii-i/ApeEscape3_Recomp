# Task MDL1b: fix the rigid parts in tools/export_model.py. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, running python, git or checking either.**

## What the first run on real data showed
Skinned batches are correct (88 bones, 54 clusters, all weight sums 1). All 44 rigid batches have garbage points (1e33) and 561 triangles have a point number out of range. The spec was wrong about 0x33 format 1:
- format 0: ptr = count plain 16-byte xyzw points (as implemented; u16 count == number of points).
- format 1: ptr = a VIF packet of `count` QUADWORDS (count*16 bytes); the second u16 is the NUMBER OF POINTS. Example: count 9, points 10, packet 00000020 80808080 (STMASK) dc010a78 (UNPACK V3-32 masked, num 10, VU address 0x1DC) then
  10 * 12 bytes, zero padding. Some packets send points as V2/V1 with the rest from STROW/STCOL. Positions arrive at VU address 0x1DC+i, normals at 0x22C+i.
- Points of a rigid batch are in BONE space, not model space: model position = v * inverse(inverseBind[cluster]), normal = rotation part of the same matrix. Checked: first point (1.712, -0.053, 0.724) of a part on cluster 1 is the
  sleeve edge at about (2.87, 12.4, -0.87).

## Change only tools/export_model.py
1. Format 1: run the existing VIF interpreter (fresh VU memory and mask/row/col state per packet) over exactly count*16 bytes and read `points` entries from the address range the packet's first UNPACK writes to; take xyz. If an entry was
   not written, warn and skip the batch. Do not use fixed lengths other than those in the data.
2. Use the correct point count in every place (range checks, normals, triangle validation).
3. Rigid batches: transform positions and normals with the bind world matrix of their cluster (cluster list 0x4C, then remap), weight 1 on that bone. The posed output must use the pose matrix of the same bone directly.
4. Default output name: strip `sortOff__`, `sortOn__`, `CullingOFF__` prefixes and any character that is not a letter, digit, `_` or `-` from material based names.
5. --list: print rigid part distances only with a new option --verbose; distance = part centre to bone, in model space.
6. New self checks: bounding box of the bind pose, of the posed mesh, and the number of points further than 1.5 x the skeleton's bounding-box diagonal from its centre (expected 0).
7. Nothing hardcoded for one character. Check the whole file once more for errors that would stop it from running.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game or the script, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MDL1b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MDL1b FINISHED ===` (or `=== TASK MDL1b BLOCKED ===`) on its own line.
