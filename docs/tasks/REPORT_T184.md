Task T184

Implemented `FIX-T184` and `PROBE-T184` in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp` only (no header changes, no build/run/commit):

- **FIX-T184** (`execDofCopy`): Removed the per-frame `dofSnapTaken` guard so every `kDofCopy` whose source is a display FBP (`tbp0 != 0x2A00u`) takes a fresh snapshot of the current backbuffer right at that point in draw order, reusing `s_dofSTexId`/`s_dofSFbo` at `512x448` without reallocation (kept the 512x448 `S` path because `rdgfx::copyBackbufferToTexture` in `rd_gfx.h` only copies to `(0, 0)-(dstW, dstH)` and does not support a destination subrect offset into `s_dofVTexId`).
- **PROBE-T184** (`logs/dof_ops.csv` `blit` rows): Added 3 columns to `blit` rows: `drawn3d` (`drawn3dThisFrame`), `bb_mean` (`-1`, no GPU readback added), and `snap_fresh` (`1` when `ok` is true for the snapshot taken for this copy, `0` otherwise).
- **PROBE-T184** (`logs/dof_ops.csv` `order` row): Recorded `t184First3dSerial` (first 3D batch `kickSerial & 0x3FFFFFFFu` across both `fg10Replay` and standard 3D draw paths) and `t184FirstCopyAfterSerial` / `t184Drawn3dAtFirstCopy` (at first `execDofCopy` call), emitting `frame,order,0x%x,0x%x,%u` once per T182 frame row-group after `draw2dUntil(0u, true)`.

STATUS: DONE
