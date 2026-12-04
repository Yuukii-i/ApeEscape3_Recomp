Task T93
Implemented PS2X_MEM_LOG=1 memory logging (PROBE-T93) with no .h edits and no shell commands run.
1. PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp:
   - Added Win32 psapi.h / NOMINMAX / psapi.lib pragma and probeMemLogOn() + probeLogMemBlock() called every 5 s from ps2xRdTexTickFrame().
   - Logs [mem] proc: working set, private bytes, peak working set via GetProcessMemoryInfo.
   - Logs [mem] tex: entry counts and approx bytes (including vector/string capacities) for g_texCache, g_glByContentId, s_texUses, g_contentMap, g_clutNotes, and remaining static containers.
   - Logs [mem] stage= when ps2xRdSceneryStageName() returns a non-empty stage.
   - Every 30 s logs [mem] vm: VirtualQuery committed MB (private/mapped/image) plus count, sum MB, and top 10 sizes of private regions >= 16 MB.
2. PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp:
   - Added ps2xRdSceneryStageName(char*, size_t) reading s_publishedStage under s_pubMutex.
3. PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp:
   - Added probeVkAlloc/probeVkFree + vkAllocateMemory/vkFreeMemory macros before RdVkState and .inc includes to track live VkDeviceMemory -> {bytes, deviceLocal, source file}.
   - Exposed ps2xRdVkLogMemStats() logging [mem] vk: total, device-local, host-visible MB, count, and per-file MB(count).
   - Note: build/runtime verification was not run (shell commands disallowed).
STATUS: DONE
