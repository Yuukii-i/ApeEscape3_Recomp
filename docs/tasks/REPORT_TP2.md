Task TP2

Updated `PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp` (marked `// DEV-TP2`) to move the real player object in `tp` and report it in `where`:

1. Added `findPlayerObject(const uint8_t *rdram, size_t *outMatchCount = nullptr)` to scan RDRAM in 16-byte steps for vtable `0x006B19A8` whose floats at `+0x40` and `+0x48` are within `1.0` of the x and z at `0x00647B00`, returning the closest match (or `0`) and logging the match count when multiple objects match.
2. Updated `handleWhereCommand` to also log `player obj=0x%08x feet=%.4f %.4f %.4f matches=%zu` from `obj+0x40` and the number of matching objects.
3. Updated `tp x y z` to take feet coordinates, locate the player object once via `findPlayerObject(rdram)` (logging `[dev] tp failed: no player object` and writing nothing if not found), and for the current frame plus the next 5 frames write `x, y, z` (preserving the 4th float) to `obj+0x40`, `+0x170`, `+0x180`, `+0x190`, and `x, y+17.5, z` to `0x00647B00` and `0x00785BC0`. Removed the old exact-match address collection from `tp`.
4. Updated the 60-frame `[dev] tp check` log to verify `s_tpPlayerObj` still has vtable `0x006B19A8` and log the feet position from `obj+0x40`.

STATUS: DONE
