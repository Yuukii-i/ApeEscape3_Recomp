Task T205

Implemented `// PROBE-T205` in `PS2Recomp/ps2xRuntime/src/lib/gs/gs_frontend.cpp`:

- Inside `GS::latchHostPresentationFrame()` in the `PROBE-T202` block (`s_t202LatchLogOn`):
  - Changed `pmode` from `request.pmode & 3u` to `request.pmode & 0xFFFFu` and added `bg = static_cast<uint32_t>(request.bgcolor & 0xFFFFFFu)`.
  - Added `uint32_t bg` to `LatchLogKey` (and `operator==`), and initialized `key` with the full `pmode` and `bg` values.
  - Updated the `[latch]` `ps2xSafeLog` format from `pmode=%u` to `pmode=%04x bg=%06x` with the corresponding arguments.
- No headers or CMake files modified; no build, game run, or commit performed.

STATUS: DONE
