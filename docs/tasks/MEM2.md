# Task MEM2: name Vulkan memory by call site, free one-shot textures early (implement this now)

FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp and PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp. NO header changes. DO NOT build, DO NOT run the game, no git. You have no search tool: use the line numbers given. Mark changed lines `// FIX-MEM2`.

## Facts (user run with PS2X_MEM_LOG=1)
Private memory 2.4 GB in a level, 2.9 GB after a second level. Vulkan memory 1.04 GB in 5914 allocations; decoded texture copies (g_contentMap) 290 MB. The renderer creates ~345 new textures per second (`decodes/s` in [rdtex]); GPU textures are freed only after 600 frames unused (rd_texture.cpp lines 1756-1781), so ~3500 mostly one-frame textures stay alive.

## A. Vulkan allocations by call site (rd_gfx_vk.cpp, probe only, active only when PS2X_MEM_LOG=1)
- Line 221 passes `__FILE__`; pass a per-call-site string instead: `__FILE__ ":" PS2X_MEM2_STR(__LINE__)` (two-level stringize macros defined right above line 221).
- probeVkAlloc (line 177) / probeVkFree (~line 210) already keep a map VkDeviceMemory -> {bytes, deviceLocal, file}; also keep per-site totals (bytes, count, device-local bytes).
- The `[mem] vk:` log (line 5707) appends the 6 biggest sites as `site=<basename:line>:<MB>MB(<count>)`.

## B. Free one-shot GPU textures early (rd_texture.cpp)
- Add `uint32_t firstFrame = 0; uint32_t useFrames = 1;` to RdContentGl (line 150) and to RdTexEntry (line 676; keep aggregate init at line 2251 valid, put the new fields last with defaults).
- Wherever an existing entry's lastFrame is set to curFrame (lines 2049, 2230 for g_texCache; 2803 for g_glByContentId; check each) do `if (e.lastFrame != curFrame) ++e.useFrames;` before the assignment. Set firstFrame = curFrame when an entry is created (lines 2251, 2867).
- In ps2xRdTexTickFrame (lines 1758-1781) the rule becomes: free if age >= 600, OR (useFrames <= 2 and age >= kOneShotAge). kOneShotAge = 60 frames, env override `PS2X_TEX_ONESHOT_AGE` (0 = old behaviour), read once in a file-scope static.
- g_contentMap (CPU copies): apply the same idea in the budget block (lines 1782-1836) only if it is simple: entries whose GL texture was freed by the one-shot rule may be erased too (use erasedNow so the epoch logic stays right). If unsure, leave g_contentMap unchanged and say so.
- Add to the existing `[mem] tex:` line (line 1671) `oneshotFreed=N` (counter of textures freed by the new rule since start).

## Report
Write docs/REPORT.md: exact lines changed for A and B, and whether g_contentMap got the rule.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MEM2`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MEM2 FINISHED ===` (or `=== TASK MEM2 BLOCKED ===`) on its own line.
