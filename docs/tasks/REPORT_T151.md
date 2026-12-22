Task T151

## Summary
Added runtime env switch `PS2X_VK_FRAMES` in `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp` (marked `// PROBE-T151`) to run the Vulkan frame loop with `1` frame in flight when `PS2X_VK_FRAMES=1`, keeping the default `2` for anything else or when unset.

## Exact Lines Changed (`PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`)
- Lines 108-116: Replaced `constexpr uint32_t kMaxFramesInFlight = 2;` with `vkFramesInFlight()`, which reads `PS2X_VK_FRAMES` once via `std::getenv` (`"1"` -> `1u`, anything else or unset -> `2u`).
- Lines 1516-1538: In `InitVulkan`, captured `const uint32_t framesInFlight = vkFramesInFlight();`, logged `[vk] frames in flight = %u\n` via `ps2xSafeLog`, and used `framesInFlight` to size `g_sdl.commandBuffers`, `cbai.commandBufferCount`, `g_sdl.imageAvailableSemaphores`, `g_sdl.inFlightFences`, and the sync-object creation loop.
- Line 2673: In `ps2xSdlPresent`, updated `g_sdl.frameInFlight = (g_sdl.frameInFlight + 1) % vkFramesInFlight();`.
- Line 3027: Updated `ps2xSdlVkFramesInFlight()` to return `vkFramesInFlight()`.
- Line 3180: In `ps2xSdlVkEndRdFrame`, updated `g_sdl.frameInFlight = (g_sdl.frameInFlight + 1) % vkFramesInFlight();`.

## Compile-Time Constant / Upper-Bound-2 Treatment
- None needed in `ps2_sdl_platform.cpp`: all per-frame containers (`g_sdl.commandBuffers`, `g_sdl.imageAvailableSemaphores`, `g_sdl.inFlightFences`) are `std::vector`s sized dynamically at runtime, and there were no `static_assert`s, fixed-size C arrays, or template arguments using `kMaxFramesInFlight`.

## Single-Slot (`PS2X_VK_FRAMES=1`) Synchronization Check
- `inFlightFences[0]` is created with `VK_FENCE_CREATE_SIGNALED_BIT`, so the first frame's `vkWaitForFences` returns immediately.
- On every subsequent frame in both `ps2xSdlPresent` and `ps2xSdlVkBeginRdFrame`, `vkWaitForFences` on slot `0` completes before `AcquireSwapImage(g_sdl.imageAvailableSemaphores[0], &imageIndex)` and before `vkResetFences` / `vkResetCommandBuffer`, guaranteeing the previous submission has finished waiting on `imageAvailableSemaphores[0]` and executing `commandBuffers[0]`.
- `renderFinishedSemaphores` remains sized per swapchain image (`actualCount`, >= 3), and `(0 + 1) % 1` keeps `g_sdl.frameInFlight == 0`. No code in `ps2_sdl_platform.cpp` assumed 2 slots.

STATUS: DONE
