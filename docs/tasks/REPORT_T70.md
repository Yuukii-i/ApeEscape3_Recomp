Task T70

## Summary of Changes
Implemented region-based HUD sheet replacement (`// FEAT-T70`) in `PS2Recomp/ps2xRuntime/src/lib/render/rd_texture.cpp` with no header changes:

1. **Manifest parsing (`rd6Scan`)**:
   - Reads `<replace dir>/regions.txt` (using `PS2X_TEX_REPLACE_DIR`, defaulting to `mods/textures`), ignoring `#` comments and blank lines.
   - Parses `<width> <height> <rows> <fnv1a64 hex> <file.png>` entries, resolving relative PNG paths against `<replace dir>`, and indexes entries by `(width, height)` in `g_regionsBySize`.
   - When `regions.txt` is absent or empty, `g_regionsBySize` remains empty with no behavioral change.

2. **Region matching & caching (`rd6TryRegionReplace`, `rd6Upload`)**:
   - On upload, after existing `<16hex>.png` replacement (`g_replaceMap`), checks `g_regionsBySize` by `(w, h)` so non-matching sizes incur only a single empty/map check.
   - Computes `fnv1a64` (default seed `14695981039346656037ull`) over the first `w * rows * 4` bytes of the decoded raw-alpha RGBA8 buffer (the exact same bytes dumped by `PS2X_RD_TEXDUMP` before alpha doubling, and `_a.png` raw alpha).
   - Caches region match/miss results per content ID / hash in `g_regionCidCache` (in addition to `g_glByContentId` and `g_texCache`).

3. **Composite image construction & filtering**:
   - Validates that the replacement PNG dimensions are `w * s` by `rows * s` for an integer scale `s >= 1`; logs and ignores invalid or missing files (marking the entry bad to avoid repeated attempts).
   - Builds a `(w * s) x (h * s)` RGBA8 buffer: the replacement PNG on the top `rows * s` rows with 0..255 alpha converted to PS2 raw 0..128 alpha via `(a + 1) / 2` (matching `<16hex>.png` replacement and `PS2X_RD_TEXDUMP` alpha doubling), and the original decoded rows `[rows, h)` upscaled nearest-neighbor below so UVs remain valid.
   - Generates mipmaps and sets linear filtering (`TextureFilter::MipLinear` for minification and `TextureFilter::Linear` for magnification).
   - Logs `[texrep] region match <file> <w>x<h> scale=<s>` once per matched file.

## Render Paths Covered
- **Batch / Content-ID path**: `ps2xRdNoteDraw` (decodes raw-alpha RGBA8 into `g_contentMap` with content ID computed around line 2083) -> `ps2xRdGetTextureForBatch` -> `rd6Upload`.
- **Fallback / Direct path**: `ps2xRdGetTexture` (decodes raw-alpha RGBA8 into `s_rgba` with content hash computed around line 1665) -> routed through `rd6Upload(hash, w, h, psm, s_rgba, false)` on both cache-update and cache-insert paths (avoiding duplicate `PS2X_RD_TEXDUMP` output while enabling both `<16hex>.png` and `regions.txt` replacement).

## Verification
- Not compiled or executed per task constraints (no shell/terminal commands run). Checked declaration order (`fnv1a64` forward-declared before `rd6TryRegionReplace`), namespaces, and types in `rd_texture.cpp` and `rd_gfx.h`.

STATUS: DONE
