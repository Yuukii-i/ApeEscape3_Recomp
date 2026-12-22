# Task BLK2 - never publish a 2D-only split segment as its own frame (black/noise bursts)

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp (no header). Mark new lines // FIX-BLK2.

## Ground truth (logs play_1222_1605 and play_1222_1613, TV studio)
- The user sees bursts of fully black frames, noise on the TV screens and jitter, 2-10 s long, mostly starting
  right after a long hitch (e.g. 515 ms hitch at 103 s -> burst 103-112 s).
- During a burst rd_view.cpp counts one extra published frame per vblank with NO main 3D draws (`[blk]`, ~60/s).
  `[cut]` line during a burst: b1=6.8/s b2p=46.7/s splitPub=111.3/s; normal seconds: b1=45-59/s b2p<5/s
  splitPub~1/s. So a flip with 2+ qualifying frame boundaries (FIX-T91, gs_frontend.cpp ~3198 pushSinglePubFrame,
  s_qualBounds ~3226, boundary-cut publish ~3566-3653) is split into several published frames.
- `[blkdump]` of those extra frames: 3 batches, 18 verts, all full-screen 512x448 sprites drawn to FBP 0 that
  read VRAM itself as a texture (TBP0 0, PSM 0x00 and PSM 0x13 = 8-bit reinterpretation, prim 0x6/0x46): the
  game's full-screen post-process pass that belongs to the 3D frame drawn just before it. Published alone, the
  renderer has no 3D under it -> black/noise; alternating with real frames -> jitter.

## What to build
1. In the split-publish path (where one flip produces more than one published frame), decide per segment whether
   it contains main 3D draws (main serials / kick records, same notion rd_view.cpp uses for serialCnt in
   ps2xRdPublish2D). A segment WITHOUT main 3D must not be published as its own frame: append its verts/batches
   (and fba/cutSeqRecs/kickRecs, keeping vert indices consistent) to the 2D list of the previous published
   segment of the same flip; if it is the first segment, prepend it to the next one; if the flip has no segment
   with main 3D at all, keep today's behaviour.
2. Do the same check for the one-boundary path only if it is the same mechanism (report what you find; do not
   change the single-frame path otherwise).
3. Count merged segments and add `blkMerged=%.1f/s` to the [cut] log line.
4. Switch: PS2X_RD_SPLIT2D_MERGE=0 restores today's behaviour. Default on.

## Acceptance (Claude + user)
- Studio run: no black bursts or TV noise after hitches; [cut] blkMerged>0 during what used to be bursts; [blk]
  lines (PS2X_STALL_LOG=1) rare. Cutscenes, transitions, blur effects, menus unchanged.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task BLK2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK BLK2 FINISHED ===` (or `=== TASK BLK2 BLOCKED ===`)
on its own line.
