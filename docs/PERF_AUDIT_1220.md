# Performance audit after BIG1, 2026-12-20

Data: logs/uprof/1220_1911 (new BIG1 exe, seaside, ~25 spawned monkeys in view, ~44 fps, Silent assumed).
Game thread = 18.76 ms CPU per frame (at 44 fps). Rule: every build must save >= 2 ms per frame on the busiest thread.
Numbers are measured self time in ms per frame unless marked [est].

## Where the game thread goes now
| ms | What |
|---|---|
| 6.83 | translated game code (top: 0x3BF9A0 level collision 0.47 self / 1.13 incl, 0x441F70 matrix 0.37, 0x441F40 0.12, 0x52028C 0.12) |
| 3.53 | hand-written graphics + native skinning (skinRunAccum 0.52 under 0x3B69D8, skinBlock_native 0.25) |
| 1.78 | slow memory / IO paths |
| 1.66 | other runtime (pose, draw setup, many small items) |
| 1.43 | calls (ps2Dcall 0.96, dispatchGuestBranch 0.43) |
| 1.15 | VU0 (run_000 0.29, flags 0.20, execFmacFast 0.19) |
| 0.80 | checkpoints / scheduler |
| 0.74 | IOP sound CPU, run synchronously inside an RPC (IopRpcBridge::handleRpc -> callFunction -> runCpu) |
| 0.50 | ntdll, mostly called from EeScheduler::run (0.24) = lock / wake work |

## Findings (prompt sections 1-5)
| # | Location | Mechanism | ms now | Smallest fix | Build |
|---|---|---|---|---|---|
| P1 | ps2_memory.cpp:3612-3641 | Every VIF1 chain kick is walked TWICE: a scan-only walk on the game thread (only to find scratchpad references) through the full std::function walker, then the real walk on the VIF1 worker (1.12 ms there). | 0.44 | A tight tag-only loop for the scan (read tag, test SPR bit/0x70000000, follow next/call/ret), no std::function, no vector. | .cpp |
| P2 | ee_gfx_decomp.cpp writers (0x3B5048, 0x3B5508, 0x3B45E8, 0x3B4A60, 0x3B4818, 0x3B9310, drawBuildDrawObjVu1Packet) | Packet builders write outside main RAM (scratchpad), so every store takes the NOINLINE slow helper -> PS2Runtime::Store -> range tests. | 0.36 + 0.13 isSpecial | File-local inline stores with a scratchpad fast path in ee_gfx_decomp.cpp only. | .cpp |
| P3 | 0x3B4290_decomp -> Store32 Slow -> writeIORegister | IO register writes (DMA/VIF regs) go the long way, plus advanceEeTimers 0.17 + acctFlushForIo 0.16 on IO/timer reads. | ~0.45 | Direct handler for the few registers this function writes; timer reads without full accounting flush when no event is due. | .cpp |
| P4 | translated hot functions | Registers live in memory (F4). tools/lean_regs.py exists, A/B 12/12 identical, 1.1x typical, 1.9x on 0x441F70, 2.6-4.9x on two others. Never applied. | 6.83 pool | Apply to the top ~20 translated functions where the A/B wins (collision 0x3BF9A0 first). Scripted, backup kept. | unity files only |
| P5 | skinRunAccum (native skin) | Per-vertex weighted accumulate, scalar. | 0.52 | SSE 4-wide accumulate, same float order per lane (bit-identical test with the existing captures). | .cpp |
| P6 | VU0 ps2x_vu0_flags | MAC/status flags computed after every op even when no later instruction reads them (from collision 0x3BF9A0, 0x239F80, 0x239EEC). | 0.20 | Skip flag computation for ops whose flags are dead in that microprogram (static liveness, per program). | .cpp |
| P7 | EeScheduler::run -> ntdll | Lock/wake every scheduler loop + dispatchGuestBranch 0.11 from run. | 0.35 | Wake only on state change; skip the mutex when no other EE thread is runnable. | .cpp |
| P8 | IOP RPC on game thread | Sound driver RPC runs the IOP CPU synchronously. | 0.74 | Answer asynchronously on the audio thread (RISKY, music timing). | .cpp |
| P9 | link order + PGO | 45.8 L1I misses / 1000 instr; order file ready but blocked by PGO (LNK1268). | [est] 0.3-0.9 | PGO retrain with /ORDER in GEN and USE. | relink + training |

## Other threads (watch: they become the limit when the game thread drops)
- VU1 thread 14.0 ms/frame at 44 fps: vpExecThreadFunc self 1.94 (spin?), buildLeanSkinVertsImpl 1.84, memcpy 1.07.
- VIF1 worker 11.6: processVIF1Data self 6.05, memcpy 2.2, the same chain walk 1.12.
- Render thread 10.6: NVIDIA driver 3.18.

## Proposed build (target >= 2 ms, estimates were too high before, so take extra)
P1 + P2 + P3 + P4 + P5 + P6 + P7 [est 0.3 + 0.3 + 0.3 + 0.6 + 0.25 + 0.15 + 0.2 = ~2.1 ms]. All .cpp or unity-file rebuilds, no header change.
P8 alone is risky but worth 0.74: add it behind a switch (default ON, env to turn off) to have margin.
P9 afterwards, as the final PGO step.
