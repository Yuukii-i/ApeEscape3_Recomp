Task T115c
Modified: PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc (no headers modified).
1. Static cluster tracking: tracks static emitter centroids across frames with matching draws (4-unit match, 2-unit stability for >= 30 consecutive frames) and calls ps2xEmittersRemember() once.
2. Remembered lights: emits candidates for enabled static remembered positions even when emitDraws is empty or pick tool is off; merges visible sprite clusters within mergeDist using sprite fade factor, competing in the 32-lamp budget with 0.25s fades and hysteresis.
3. Non-static entries: sprite-driven emitter lights fade out over 0.5s after last seen.
4. Repeat frames: rd_gfx_vk.cpp:3036-3037 clears emitDraws every beginFrame(), so !frame.newComposition frames lost sprite lights; fixed by reusing the previous guest frame's sprite clusters on !frame.newComposition.
5. Added 2s [emitlight] diagnostic log while enabled entries exist.
6. Not compiled or run (no shell commands per task rules).
STATUS: DONE
