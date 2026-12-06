Task T110
- Verified: IOP only advanced via `IopEmulator::runEeCycles` from `EeScheduler::accountCycles`, so SG2/IOP stalled during the hold while SPU2 wallclock mixer pushed silence (T108).
- `ps2_spu2_audio.cpp`: removed the T108 `ps2xLevelHoldActive()` silence push in `mixerThreadMain` so wallclock SPU2 mixing continues; `PS2X_SPU2_GUESTCLOCK` behaviour is unchanged.
- `Kernel/EeScheduler.cpp`: in `VBlankStart` hold loop, advance IOP in real time at 294.912 MHz (`m_runtime.advanceIopEeCycles`) in ~1 ms steps clamped to 20 ms, without running EE guest code or advancing `m_eeCycle`/EE timers.
- `ps2xCid1Vblank` (EE-side CID1/RPC replies) and `ps2xSpu2GuestVblank` (`PS2X_SPU2_GUESTCLOCK=1` only) are not driven during the hold; IOP->EE SIF commands queue normally in `EeScheduler` until release.
- `iop_emulator.cpp`: keep `g_sg2Diag.vblankDelivered` updated in `runCycles` so `getSg2DiagSnapshot` reflects IOP vblanks during the hold; `EeScheduler.cpp` logs `[hold] audio iopMs=... iopVb=... sg2ticks=...` on hold exit.
- EE-dependent audio note: SG2 sequenced music runs solely on IOP+SPU2, but any streamed audio refilled by EE guest code (e.g. via `sceSifSendCmd` cid=1 / `cid1` or EE-driven `sceSdRemote` `BlockTrans`) cannot refill while EE is frozen.
- No `.h` files edited; no commit; build/run not executed (shell commands disabled per task instructions).
STATUS: DONE
