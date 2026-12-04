# Task DRP: Discord Rich Presence (do everything yourself, end to end)
Implement now. You are fully responsible: code, build, fix your own errors until it compiles, and report. No reviewer will read
your code. You MAY build with `tools\build.bat` (or `cmake --build build --config Release` in a VS x64 prompt); only when
ps2EntryRunner.exe is not running. DO NOT run the game, DO NOT commit or push, do not touch recomp_source/.
- Where: PS2Recomp/ps2xRuntime. Edit .cpp files and CMakeLists.txt only; put the whole feature in new files
  src/lib/platform/ps2x_discord.cpp (+ a small header included only by .cpp files that call it). Changing existing runtime .h files
  forces an hours-long rebuild: don't.
- No SDK or third party library: speak Discord's local IPC directly on Windows (pipes \\.\pipe\discord-ipc-0..9, frame =
  int32 opcode + int32 length + JSON; handshake {"v":1,"client_id":...}, then SET_ACTIVITY with pid and a nonce). Non-Windows: no-op.
- Run on its own background thread, never block the game; silently retry every 15 s if Discord is closed; update only on change
  (at most every 15 s); clear the activity and join the thread on exit.
- Config: file `discord.ini` in the working directory: enabled=0|1 (default 0), client_id=, large_image=logo, large_text=Ape Escape 3,
  details=, state= . Missing file or empty client_id = feature off. Add commented example `discord.ini.example` in the repo root.
  Never hardcode an ID.
- Content: details "Ape Escape 3 (PC recomp)", state = current level, elapsed timer from game start. Find where the current stage
  name is known (see the stage change hook in src/lib/render/rd_scenery.cpp) and map internal names (seaside_a, woods_a, ...) to
  readable text with an overridable `[names]` section in discord.ini; unknown = raw name; menus/no stage = "In menus".
- Do not send anything else (no user names, paths or machine info).
- Log `[discord] connected`, `[discord] off: <reason>` once each.
- Finish: build must succeed with no errors. Write docs/DISCORD_SETUP.md (steps for the user: create an application in the Discord
  developer portal, copy the Application ID, upload an art asset named logo, fill discord.ini, what to expect). Overwrite
  docs/REPORT.md: first line `Task DRP`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <why>`. End chat with
  `=== TASK DRP FINISHED ===`.
