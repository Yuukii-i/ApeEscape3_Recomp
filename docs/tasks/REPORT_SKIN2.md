Task SKIN2

## Summary
Enabled `g_nativePose` and `g_nativeSkin` by default in `PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp` and added startup state logging.

## Changes
- [ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp#L48971-L48983): Changed `g_nativePose` (`PS2X_NATIVE_POSE`) and `g_nativeSkin` (`PS2X_NATIVE_SKIN`) initializers to default to `true`, disabling only when the environment variable is `"0"` (`// NATIVE-SKIN2`).
- [ee_gfx_decomp.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/decomp/ee_gfx_decomp.cpp#L50188): Added `ps2xSafeLog("[native] pose=%d skin=%d\n", g_nativePose ? 1 : 0, g_nativeSkin ? 1 : 0);` in `ps2xNativeModelInstall` (`// NATIVE-SKIN2`).

## Verification
- Checked [lean_ab.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp#L604-L607) and [lean_ab.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/lean_ab.cpp#L971-L972): `ps2xLeanAbRun` saves `g_nativePose`/`g_nativeSkin`, forces both to `false` while running the A/B comparison against `g_prevSamplePoseFn`/`g_prevSkinBlockFn`, and restores them afterward.
- Checked [dev_console.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp#L653-L674) and [dev_console.cpp](file:///C:/ApeEscape3_Recomp/PS2Recomp/ps2xRuntime/src/lib/dev/dev_console.cpp#L802-L838): `capThunkImpl` writes capture inputs before calling `orig`, and `pose on|off` / `skin on|off` commands directly update `g_nativePose` / `g_nativeSkin`.
- No headers modified; braces and declarations checked by inspection (no build/run executed per instructions).

STATUS: DONE
