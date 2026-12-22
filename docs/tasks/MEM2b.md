# Task MEM2b: forget cached sampler params when a texture is freed (implement this now)

FIRST RULE: use ONLY file read and file edit tools; NEVER run any terminal/shell command (it is auto-denied and stops you). Edit ONLY PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp and PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp. NO header changes (declare with `extern` in the .cpp that calls). DO NOT build, DO NOT run the game, no git. Mark changed lines `// FIX-MEM2b`.

## Bug (user: UI textures, mostly the gadget UI, randomly turn sharp)
rd_view.cpp `rdBindTex` (lines 1530-1557) caches wrap/filter params per texture id in `g_rdc.texParamsVec[texId]` (or `g_rdc.texParams[texId]` for big ids) and skips setTextureWrap/setTextureFilter when the cached value equals the wanted one. When a texture is freed (rd_texture.cpp `freeOwnedTexture`, line 207, calls `rdgfx::freeTexture`), its id can be reused by a new texture, but the cached params stay. The new texture then never gets its filter/wrap set and keeps the creation default (sharp).

## Fix
1. In rd_view.cpp add `void rdForgetTexParams(unsigned int texId)` next to rdBindTex: set the cached entry for that id to 0 (vector entry if texId < size, else erase from the map). Same thread as rdBindTex (render/main thread); if g_rdc is used from another thread anywhere, say so in the report.
2. In rd_texture.cpp declare `extern void rdForgetTexParams(unsigned int texId);` and call it in freeOwnedTexture right before `rdgfx::freeTexture(glId)`.
3. Read rdgfx_vk createTexture / freeTexture in rd_gfx_vk.cpp (search near setTextureFilter at line ~4876 and freeTexture) and state in the report whether ids are really reused and what filter a new texture starts with. Check if any other place frees textures without freeOwnedTexture (in rd_texture.cpp only, e.g. direct rdgfx::freeTexture calls) and add the same call there.

## Report
Write docs/REPORT.md: lines changed, id reuse answer, other free sites found.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line `Task MEM2b`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line earlier. Then end your chat reply with exactly `=== TASK MEM2b FINISHED ===` (or `=== TASK MEM2b BLOCKED ===`) on its own line.
