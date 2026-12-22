# Cycle audit of the main game thread, 2026-12-19

**Data.** `ps2EntryRunner_pgo.exe`, level onsen_a (start point, 60 fps), 50 s, 46,253 instruction-pointer samples (`logs/ipsample3.txt`);
call counters from `[prof3]` (`logs/ip2_err.txt`); disassembly of the shipped exe; scratch compiles of 8 hot functions with the build's own command line.
The thread is busy inside the exe for 64% of samples = about 10.7 ms of each 16.7 ms frame. Slow spots cost about 20 ms, so shares may shift there.

**Not available.** PCSX2's debugger was not reachable, so there is no PS2 basic-block trace: "more than 3x its PS2 share" cannot be proven per function.
Used instead: PC instructions generated per PS2 instruction. No hardware counters (PMC) and no vectorizer remarks were collected.

**Yardstick.** PCSX2's own EE thread needs 9.96 ms per frame in the shop (P376). Part of the 10x is the price of exact PS2 behaviour, not waste.

## Result of the speed test (added after the audit; supersedes the F1 and F4 estimates below)
A/B on 20 saved game moments of 10 functions, same compiler settings as the game (`logs/leanab2_err.txt`). Results identical in 20 of 20; 18 timed.
- **F1 alone:** about 1.03x to 1.29x on 7 of 9 timed functions, typically 1.1x. Two that mostly run other functions show no change. My 10-15% estimate for the thread was too high; about 5% is realistic [INFERRED].
- **F1 + F4:** 2.6-4.9x on `sub_00102018` and `sub_001024CC`, 1.9x on `sub_00441F70`, 1.05-1.2x on `sub_0027B164` and `sub_0035AB88`, none on `sub_0035A1CC`, slower in one case on `sub_0027B8DC` (0.82x).
- The test runs warm and repeated, so cache effects of smaller code are not included.
- **Consequence:** no overnight rebuild for F1 alone. Apply F1 + F4 per function, only where the test shows a win.

## Where the 10.7 ms goes
| Share | ms | What |
|---|---|---|
| 38.9% | 4.2 | translated game code |
| 19.1% | 2.0 | graphics-library functions rewritten by hand (`ee_gfx_decomp.cpp`) |
| 16.0% | 1.7 | calls and checkpoints |
| 7.4% | 0.8 | VU0 |
| 6.2% | 0.7 | sound CPU (IOP) |
| 5.0% | 0.5 | memory helpers that should be inline |
| 7.4% | 0.8 | rest |

Inside the translated code: stack traffic 19%, address mask/range checks 11%, register-file loads and stores 17%, function entry/exit 8%,
`pc` stores 4%, return from the address-check call 2%, debug-hook tests 2%, **the actual PS2 memory access 0.8%**, other work 35%.

## Priority
| # | Finding | Expected gain, share of thread time [INFERRED] | Build |
|---|---|---|---|
| F1 | Memory helpers are real calls; 3 checks per access | 10-15% | overnight; hand-rewritten part alone: normal |
| F2 | Function table is 10.8 MB, so calls miss the cache | 2-3% | overnight |
| F3 | Checkpoint is 2 nested calls, 99.9% answer "no" | 2-3% | overnight (inline part) |
| F4 | Registers live in memory, not in PC registers | unknown until the running test | overnight |
| F5 | Float helpers: debug test plus special-value test per operation | 1-2% | overnight |
| F6 | `qfsrv` done byte by byte through memory | under 0.5% | overnight |
| F7 | Debug leftovers in translated code | about 0, cleanup | overnight |

F1 to F3 and F5 together: about 15-23%. The slow spots need about 20%.

---

### 1. Hot-Path & CFG Inflation Audit

**F2. Sparse function table**
- **Location:** `include/ps2_dcall.h:52` `ps2Dcall`; `register_functions.cpp:9` (1,351,826 slots)
- **Mechanism:** one 8-byte slot per PS2 instruction address = 10.8 MB for about 23,000 functions. Each call target sits in its own cache line. 43% of `ps2Dcall` samples are on the instruction right after the table load (`mov rsi,[rcx+rax*8]` at exe+0x30D83). The target is a constant, yet four range tests run first.
- **Multiplier Estimate:** 2.37 M calls/s = 39,500 per frame, about 57 cycles each in `ps2Dcall` alone (6.8% of the thread), about 25 of them on the table load.
- **Smallest Safe Fix:** one packed pointer per function (`fn_XXXXXXXX`, about 190 KB in total) filled at start-up; `PS2_DCALL` reads it directly. `replaceFunction` updates it too, so hooks and rewritten functions keep working.
- **Verification:** same replay, `dc` counter unchanged, `ps2Dcall` share falls from 6.8% to below 4%.

**F3. Checkpoints**
- **Location:** `ps2_runtime.cpp` `PS2Runtime::eeCheckpointDue` -> `Kernel/EeScheduler.cpp:822` `EeScheduler::checkpointDue`
- **Mechanism:** every loop back-edge calls two functions, reads per-thread state, the current thread's record and `pc`, and tests two address ranges before adding to a counter.
- **Multiplier Estimate:** 2.6 M/s = 43,500 per frame; only about 24 per frame (0.06%) return "due". About 28 cycles each, 3.7% of the thread.
- **Smallest Safe Fix:** keep the countdown in the CPU state: `if ((ctx->budget -= n) >= 0) continue;` and call the current function only when it runs out or an event sets the budget to 0. The address-range special cases must be checked when the budget is set. **Do not remove checkpoints:** they deliver interrupts and thread switches.
- **Verification:** `ckptTrue` per frame and the order of thread switches identical on a replay; checkpoint share below 1%.

**De-inlined helpers:** yes, see F1. **Interpreter loops left in hot functions:** none found. **Indirect calls:** `dispatchGuestBranch` 1.6%, about 2,250 `ic` per frame; not a main cause. **Tail calls:** not checked.

### 2. Memory & Address-Translation Tax

**F1. The memory fast path is not inline (main finding)**
- **Location:** `include/ps2_runtime_macros.h:18` `#define PS2_FORCEINLINE inline // not __forceinline: C1002 heap exhaustion`; `READ32` :639, `WRITE32` :683; `ps2_runtime.h:490` `isSpecialAddress`; `ps2_runtime.h:246` `ps2TraceGuestWrite`
- **Mechanism:** per access: call `isSpecialAddress`, test its result, mask the address, test for wrap-around, then load. Writes add two debug tests (`g_ps2wwLen`, `g_an1`). Each call also makes the compiler save live values to the stack. Masks are repeated inside loops, never hoisted.
- **Multiplier Estimate:** 389 `isSpecialAddress` call sites in 8 functions. `sub_00441F70` (matrix multiply): 30 PS2 instructions became 1,438 (48x). `sub_0035AB88` (memory fill): 35 became 753 (22x). Slow paths are included in these static counts.
- **Smallest Safe Fix:** one test, `if (addr <= 0x01FFFFF0)`, then the load or store. Everything else (scratchpad, I/O, wrap-around) goes to one out-of-line function holding today's code. One small helper instead of three nested ones should also avoid the old out-of-memory error; the 8 functions compiled without it.
- **Measured on 8 functions, whole-function static counts:** instructions 44,270 -> 34,264 (-23%); calls 2,477 -> 1,408 (-43%); conditional branches 2,761 -> 1,903 (-31%); stack accesses 7,407 -> 1,531 (-79%).
- **Verification:** A/B replay on saved game states (RAM, scratchpad, all registers identical), running now; then the level benchmark.

**F1b. The hand-rewritten functions pay the same tax**
- **Location:** `src/lib/decomp/ee_gfx_decomp.cpp`, e.g. `sub_003BA2A0_decomp` :12840
- **Mechanism:** they are not idiomatic C++: they still use `READ/WRITE/GPR_*(ctx, n)` on the fake register table, plus 378 checkpoint calls.
- **Multiplier Estimate:** 19.1% of the thread.
- **Smallest Safe Fix:** the F1 helpers defined inside this one .cpp. **No header change and no overnight rebuild.**
- **Verification:** same A/B replay on `sub_003BA2A0`, `sub_003B5048`, `sub_003B1268`.

**Not a cause**
- Scratchpad: about 100 accesses per frame take the slow path, direct copy.
- I/O registers: about 700 writes per frame; `writeIORegister` about 1.1%.
- Byte swapping: none. `memcpy` in helpers compiles to a plain load.
- `volatile` or fences in hot code: below 0.05% of samples.
- `__restrict`: tested, no effect (C403).
- False sharing between threads: not measured.

### 3. Emotion Engine (R5900) & SIMD/Flag Emulation Overhead

**F4. Registers stay in memory**
- **Location:** all of `recomp_source/`; `ctx->pc`, `in_delay_slot`, `branch_pc` stores
- **Mechanism:** every PS2 instruction loads its inputs from `ctx`, stores its result, and often stores `pc`. Delay slots add three bookkeeping stores (654 places in 16 hot functions).
- **Multiplier Estimate:** 17% of translated-code samples are register-file traffic and 4% `pc` stores.
- **Smallest Safe Fix:** `tools/lean_regs.py` (done, results identical in 12 of 12 tests).
- **Caution:** after F1 the extra static gain is mixed: smaller in four functions, larger in `sub_0026831C` and `sub_002805B8`, which make many calls. Apply per function, only where it wins.
- **Verification:** the running A/B test.

**F5. Float helpers**
- **Location:** `ps2_runtime_macros.h:434-439` (scalar), `:474` `ps2_vfinish_core`
- **Mechanism:** each operation tests a debug flag, tests for special values, and flushes tiny results to zero by hand. The math itself is native SSE.
- **Multiplier Estimate:** 28 vector operations in `sub_00441F70` produce 28 debug calls and 28 slow-path calls in the code.
- **Smallest Safe Fix:** remove the debug test. Separately test the CPU's flush-to-zero mode (MXCSR FTZ) in place of the manual flush.
- **Verification:** bit comparison on random and captured inputs, special values included, before any game run.

**F6. `qfsrv`**
- **Location:** `ps2_runtime_macros.h:1132` `ps2_qfsrv`
- **Mechanism:** writes bytes to the stack, shifts them in a 16-step loop and reads back 16 bytes, which also stalls the CPU.
- **Multiplier Estimate:** 29 uses in 16 hot functions; 0.37% of the thread.
- **Smallest Safe Fix:** `_mm_shuffle_epi8` or an unaligned load from a 32-byte buffer for whole-byte shifts, which is what games use.
- **Verification:** exhaustive test of all shift amounts on random data.

**Correctness, not speed**
- Float compares (`FPU_C_OLT_S` :1117) use PC rules, not PS2 rules. Confirmed cause of the frozen car monkeys; fix in the same rebuild.
- Rounding mode (toward zero) is set once per thread. Flush-to-zero is off.
- VU0 functions set the rounding mode again at entry and exit (`vu0_func.inc:316` and others) although the thread already has it. Cost not measured.

### 4. VU0 / VU1, DMA, and Sync Stalls
- **Busy-waiting on the game thread:** not the problem in this level. 36% of samples are outside the exe at 60 fps, which fits waiting for the next frame. In the TV studio the same thread waits 33% of the time, so that slowdown is a separate case.
- **DMA/GIF submission:** 0.6%. **Renderer on this thread:** 0.2%. No per-vertex callbacks seen here.
- **Packet rebuilding:** real. The 19.1% in `ee_gfx_decomp.cpp` builds PS2 graphics packets that the VU1 and GS threads then decode again. Removing that is the long-term native graphics path, not a small fix.
- **VU1:** runs on other threads and is not covered here.

### 5. Host Compiler & ABI Regressions
- **Inlining disabled on purpose:** F1. The largest compiler problem.
- **No profile data for translated code:** only our runtime uses PGO. An earlier clang test of PGO on this code gave no gain (C290), so it is not a priority.
- **Stack spills, now -> F1 fix:** `sub_0052028C` 3,446 -> 246; `sub_0026831C` 1,319 -> 172; `sub_00102018` 1,066 -> 925; `sub_003BF9A0` 1,384 -> 66. The main trigger is the number of calls.
- **Vectorization:** not relevant here; the hot code is scalar game logic and already-SIMD math.
- **F7. Debug leftovers:** 310 probe or print lines in `recomp_source/`. `sub_002805B8.cpp:818, 904, 938` counts every call and prints one line per 100. Negligible cost, but it should go.

## Order
1. Read the running A/B result. If F1 is not clearly faster in real time, stop here.
2. F1b (normal build), then the level benchmark.
3. One overnight rebuild: F1, F2, F3, F5, F6, F7 and the float-compare fix.
4. F4 per function, only where it wins. PGO retraining last.
