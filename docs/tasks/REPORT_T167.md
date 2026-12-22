Task T167

## PNG Writer Used
- Reused `t160WritePng24` (24-bit RGB PNG writer using `t160Crc32` and uncompressed deflate blocks) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp:685-775`, exposed via non-static wrapper `ps2xT167WritePng24` at `rd_view.cpp:777-780`.

## Changes (`// PROBE-T167`, `.cpp` only, gated by `PS2X_T167=1`)
1. `PS2Recomp/ps2xRuntime/src/lib/platform/ps2_sdl_platform.cpp`:
   - `ps2_sdl_platform.cpp:107`: Defined `std::atomic<uint32_t> g_t167MarkFlickerSeq{0}` right after `g_t166MarkFlicker` (needed because `rd_view.cpp` resets `g_t166MarkFlicker` via `exchange(0u)` before `endFrame()`).
   - `ps2_sdl_platform.cpp:1895`: Incremented `g_t167MarkFlickerSeq` on `SDL_SCANCODE_F10` alongside `g_t166MarkFlicker`.

2. `PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`:
   - `rd_view.cpp:777-780`: Added `ps2xT167WritePng24` wrapper around `t160WritePng24`.
   - `rd_view.cpp:936-953`: Added `T167FrameStats` and `ps2xRdGetT167FrameStats` before `csLogFrame` to expose `csvFrame`, `dof_matched`, `cand3d`, and `n2d_total`.
   - `rd_view.cpp:964-971`: Recorded per-frame `dof_matched`, `cand3d`, `n2d_total` at the top of `csLogFrame` (works even when `PS2X_CS_LOG` is off).
   - Reused existing `ps2xRdGetCsvFrame()` at `rd_view.cpp:11096-11099`.

3. `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`:
   - `rd_gfx_vk.cpp:87-98`: Added `extern` declarations (`g_t167MarkFlickerSeq`, `ps2xRdGetCsvFrame`, `ps2xRdGetT167FrameStats`, `ps2xT167WritePng24`) and `t167Enabled()` (`PS2X_T167=1`).
   - `rd_gfx_vk.cpp:554-576`: Defined `kT167W=320`, `kT167H=240`, `kT167RingCap=90`, `T167ReadbackSlot`, and `T167RingFrame`.
   - `rd_gfx_vk.cpp:740-753`: Added `RdVkState` ring, staging slot, downscale image, and F10 dump thread members.
   - `rd_gfx_vk.cpp:924-965`: Cleaned up `t167DumpThread`, `t167Slots`, `t167DownImage`, and `t167DownMem` in `~RdVkState()`.
   - `rd_gfx_vk.cpp:3044-3045`: Resized `s_vk.t167Slots` to `framesInFlight` in `init()`.
   - `rd_gfx_vk.cpp:3188-3209`: Collected completed `t167Slots[frameIdx]` staging buffer after fence wait in `beginFrame()` into the 90-frame `t167Ring` (~27.6 MB).
   - `rd_gfx_vk.cpp:3740-3833`: In `endFrame()`, blitted `srcImage` to 320x240 RGBA8 `t167DownImage` (`VK_FILTER_LINEAR`) and copied to `t167Slots[curFrame].buf` via `vkCmdCopyImageToBuffer` with `csvFrame` and `T167FrameStats`.
   - `rd_gfx_vk.cpp:3912-3979`: After `ps2xSdlVkEndRdFrame()`, checked `g_t167MarkFlickerSeq` with a 3-second cooldown and spawned a worker thread to write `logs/t167/m<N>/f<csvframe>.png` and `logs/t167/m<N>/index.txt`.

Note: No shell/terminal commands or builds were run per instructions.

STATUS: DONE
