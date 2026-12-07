Task T112
Implemented F1 "Emitter pick" click-to-identify and periodic [emitscan] glow measurement:
- rd_texture.cpp: track glId -> {contentHash, w, h} in g_texMetaByGlId (cleaned in freeOwnedTexture) and expose ps2xRdLookupTexMeta().
- rd_gfx_vk.cpp: add runtime-only Emitter pick state (ps2xEmitPickGet/Set/Click/LastText); when enabled, record 3D draws (EmitDrawRecord) in drawArrays/drawIndexed and enable enhTrack; zero cost when off.
- rd_enhance_vk.inc: add emitPickProcessFrame() in enhanceApply() to hit-test triangles on click with per-pixel depth simulation, unproject world pos, count same-texture draws + up to 4 others, log [emit] click, and every 2s log [emitscan] for additive 3D draws grouped by texture hash with centroid stability.
- ps2_debug_panel.cpp: add "Emitter pick" group with checkbox, game-view LMB click capture (!WantCaptureMouse), and last pick readout.
Not compiled or run in this session (shell commands disabled by task instructions).
STATUS: DONE
