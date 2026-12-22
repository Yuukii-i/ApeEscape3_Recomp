# Task STUDIO5 - VIF1_MARK write from the EE without a VIF1 fence

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/ps2_memory.cpp (no header). Mark new lines // PERF-MK1.

## Ground truth
- Log play_1222_1427 (sampler, TV studio zone with a second TV screen, 20-38 fps): the EE thread spends ~20% of
  its samples in `ps2_vif1_fence < PS2Memory::writeIORegister < PS2Memory::write32`, owner guest function
  0x284268 (owner samples ~1000 per 5 s).
- Guest loop 0x284280..0x2842b8 (recomp_source/sub_00284268_0x284268.cpp lines 153-232): jal 0x435A00, then
  `lw t7, VIF1_MARK (0x10003C30)`, `sw zero, VIF1_MARK`, test bit 0x4000, and on a hit `sw 8, VIF1_FBRST
  (0x10003C10)` (STC) and handle the mark. The FBRST.STC write already skips the fence (PERF-V1K, ps2_memory.cpp
  ~2673) and the MARK read returns g_vif1PublishedMark without a fence (~4957). The MARK write does NOT: it falls
  to `ps2_vif1_fence()` at ~2683, so every loop pass waits until the VIF1 worker has finished ALL queued work.
- Mark delivery runs through the mark queue (FIX-BB, ~1409-1484, PS2X_VIF1_MARKQ default on): the worker pushes
  marks (ps2xMqPushIrq), the EE reads g_vif1PublishedMark, STC pops (ps2xMqOnStc), a CPU MARK write sets the
  queue front (case 0x10003C30 at ~2733).

## What to build
1. In writeIORegister, next to the PERF-V1K FBRST.STC shortcut (~2673) and with the same conditions
   (address == 0x10003C30, !t_onVif1Worker, markNoFenceEnabled(), ps2xMqActive(), !(ps2xAxActive() && s_axStalled)),
   handle the MARK write without the fence:
   - m_vifWriteCount.fetch_add(1);
   - g_vif1PublishedMark.store(value & 0xFFFF); g_vif1PublishedStatBits.fetch_and(~(1u<<6));
     ps2xMqSetFront(value & 0xFFFF)  (exactly what case 0x10003C30 does on the published side);
   - store the value in a new std::atomic<uint32_t> g_vif1PendingMark plus std::atomic<bool> g_vif1PendingMarkSet;
   - return true.
2. Where the pending STC is applied after the fence (~2684, and any other place g_vif1PendingStc is consumed),
   also apply a pending MARK: if g_vif1PendingMarkSet.exchange(false): vif1_regs.mark = pending & 0xFFFF,
   m_ioRegisters[0x10003C30] = same, vif1_regs.stat &= ~(1u<<6). Read every reader of vif1_regs.mark and of
   m_ioRegisters[0x10003C30] (EE and worker side) and confirm none needs the value before that point; if one
   does (e.g. the worker reads vif1_regs.mark before writing a new mark), report it and apply the pending value
   there too. Do not let a pending CPU write overwrite a mark the worker set later: if the worker writes
   vif1_regs.mark (MARK vifcode), it must clear g_vif1PendingMarkSet first.
3. Switch: env PS2X_MARK_NOFENCE=0 restores the old (fenced) path. Default on.
4. Counter: when PS2X_STALL_LOG=1 or PS2X_L2H_LOG=1, print once per second `[mk] nofence=%u fenced=%u` for MARK
   writes (use the existing once-per-second pattern in this file, or a steady_clock check).

## Acceptance (Claude + user)
- The second-screen zone: the ps2_vif1_fence<writeIORegister<write32 wait drops by >= 2/3; fps clearly higher.
- TV screens, radar, cutscenes and a normal level behave as before (no hangs: the mark loop must still see every mark).

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STUDIO5`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STUDIO5 FINISHED ===` (or `=== TASK STUDIO5 BLOCKED ===`)
on its own line.
