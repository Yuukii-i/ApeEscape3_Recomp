Task T115
Implemented emitter table, F1 UI, runtime emitter lights, and 32-lamp budget/fade.
- Added src/lib/render/rd_emitters.h (left rd_enhance.h and rd_lamps.h untouched).
- rd_lamps.cpp: added emitters.ini load/save and CRUD API in the enhanced folder.
- rd_gfx_vk.cpp: enabled additive 3D draw recording when enabled emitters exist; added click metadata & stats getters.
- rd_enhance_vk.inc: shared T112/T115 draw projection helpers; clustered matching draws by mergeDist, scaled by sprite fade, and competed with hand-placed lamps for kRdMaxLamps (32) with 40-unit hysteresis and 0.25s fade-in/out.
- ps2_debug_panel.cpp: added "Make this emit" (rejecting non-additive or depth-written draws), entry list/editor, "Save emitters", and active/candidate readout.
- Glow: skipped T3 bloom mask because fx_bloom.frag takes only uSrc (no mask input); emitter glow is passed via uLampGlow.
- Seeded logs/enh_try/emitters.ini with lantern (a9a5bcc1e0c3d233) and carousel (d212cf20e6be647e).
- Not compiled/tested (no shell commands run per instructions).
STATUS: DONE
