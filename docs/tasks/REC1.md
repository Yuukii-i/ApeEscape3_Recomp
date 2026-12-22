# Task REC1: call recorder for comparing two level loads. Implement this now.

**FIRST RULE: use only your file tools (view file, list directory, grep/search, edit, write). Terminal commands are blocked here: a single attempt ends the whole run and loses the work. Do not use one for searching, listing, git or checking either.**

## Goal
We load the same level twice (once without monkeys, once with) and compare which guest functions ran, how often, from where
and with which arguments. Functions seen only in the second load are the monkey/enemy creation code.
PCSX2 cannot answer this: its debugger has no call counting. This is a dev-only tool, off by default.

## Files (.cpp only, NO header changes, they would cause an hours-long rebuild)
- PS2Recomp/ps2xRuntime/src/lib/ps2_dcall.cpp
- PS2Recomp/ps2xRuntime/src/lib/ps2_runtime.cpp
- PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp
Mark every changed line or block // DEV-REC1. Use plain `extern` declarations inside the .cpp files to share symbols.

## What to build
1. Switch: env PS2X_CALLREC=1, read once at start-up into `extern const bool g_callRecEnabled` (define it in ps2_dcall.cpp,
   above g_ps2DcallSlowMode, so it is initialised before it is used there). When set, g_ps2DcallSlowMode must return true,
   so every PS2_DCALL goes through PS2Runtime::dispatchGuestBranch.
2. Hook: in PS2Runtime::dispatchGuestBranch (ps2_runtime.cpp, about line 5825) add g_callRecEnabled to `anyRare`. At the very start of
   dispatchGuestBranchRare (about line 5721), when g_callRecEnabled and recording is active, call
   `ps2xCallRecNote(targetPc, sourcePc, (int)kind, ctx)`. It must not change ctx, guest memory, timing accounting or the return value.
   Record calls AND jumps (a tail jump `j func` enters a function too).
   Check that dispatchGuestBranchRare behaves as before for its other users and returns false for "continue normally".
3. Data, all in ps2_runtime.cpp or ps2_dcall.cpp, touched only by the game thread while recording:
   - per target pc: total count, order number of the first call (a running counter), kind of the first call, and for the first 6 calls: sourcePc,
     ra, a0, a1, a2, a3 (low 32 bits of r31, r4..r7) and, when a0 is a valid main-RAM address (a0 & 0x1FFFFFFF < 0x02000000, 4-aligned, not 0), the
     32-bit word at that address (the object's vtable).
   - per (sourcePc, targetPc) pair: count and order number of the first call.
   Use std::unordered_map with reserve(65536) or similar. Cap each map at 400,000 entries and log once if the cap is hit.
4. Dev console commands (dev_console.cpp, same style as `cap`): `rec start` and `rec stop <name>`. The console runs on another thread, so only set
   atomics there (name behind a mutex). The game thread handles the request at its next hook call: start = clear the maps and begin;
   stop = end recording, MOVE the maps out and write the files on a separate std::thread so the game does not stall.
   <name>: keep only [A-Za-z0-9_-], at most 40 characters; if empty use "rec". If PS2X_CALLREC is not set, log `[rec] needs PS2X_CALLREC=1`.
5. Output, logs/callrec/<name>_fn.csv and logs/callrec/<name>_edge.csv (create the folder):
   fn:   target,count,first_order,kind,src1,ra1,a0_1,a1_1,a2_1,a3_1,vt_1, ... the same 7 columns for calls 2..6 (empty when absent)
   edge: source,target,count,first_order
   Hex without 0x, 8 digits, for addresses and registers; decimal for counts. Sort fn by first_order, edge by first_order.
   Join the writer thread or make it safe at exit: closing the game must not crash or lose a file that is being written.
6. Log `[rec] started`, `[rec] stopped name=<name> calls=<n> functions=<n> edges=<n>`, `[rec] written <path>`.

## Acceptance
- With PS2X_CALLREC unset, behaviour and speed are as before: the only added cost is one constant in the `anyRare` test.
- With it set and `rec start` / `rec stop a` sent, both CSV files appear and the game keeps running.

## How to finish (always, also after errors)
Use only file tools (read, search, edit, write). Never run a terminal command. DO NOT build, DO NOT run the game, DO NOT use pcsx2, DO NOT commit.
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task REC1`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK REC1 FINISHED ===` (or `=== TASK REC1 BLOCKED ===`) on its own line.
