Task T72

## Summary
Implemented `tools/cookie3d/render_cookie.py` targeting Blender 5.3 headless (`blender -b -P tools/cookie3d/render_cookie.py`) without running any shell commands.

### Implemented Details
- **Output & Camera**: 320x320 RGBA PNGs with transparent film, `Standard` view transform, `None` look, orthographic camera (`ortho_scale = 320.0`, 1 Blender unit = 1 pixel) at `(0, -500, 0)` looking `+Y`, rendering `refs/cookie3d/frame_<name>.png` for `("front", 0)`, `("t1", 45)`, `("t2", 66)`, and `("edge", 90)`. Positive yaw rotates around `Z` by `-radians(yaw)` so the front face turns screen-left and the thick side shows on the right.
- **Model**:
  - Beveled disc: radius 139, thickness 62, bevel 14, flat front/back faces, split into Front/Side/Back material slots.
  - 28 balls: UV spheres radius 11.5 on `r = 112` protruding 9 units from the front face.
  - Cloud ring: closed tube (radius 2.5) along `r(a) = 94 + 7*|sin(8a)|`.
  - 8 holes at the specified pixel coordinates: dark discs (radius 5.5) with a thin light lip arc below each.
  - Lettering: custom `M`/`C` SVG path parser with cubic Bezier sampling, transformed by `x' = -2 + 1.08*x`, `y' = -3 + 1.08*y`, swept as a radius 3.5 tube with spherical end caps, plus a `(+2, +2)` offset light copy slightly lower in height.
  - Speckles: 40 seeded random (`random.Random(42)`) front speckles inside `r = 88` (avoiding holes) plus 32 back speckles.
  - Back face: darker brown toon material, raised rim ring (`r = 110`), and speckles.
- **Look & Outline**:
  - Emission-only 3-stop toon materials using `ShaderNodeNewGeometry` (`Normal`, world space) dotted with an upper-left-front light vector, sRGB-to-linear converted colors, toasted outer band (`r > 122`), and analytical 28-ball down-right contact shadows in the front face shader.
  - Inverted-hull outline (`OUTLINE_OFFSET = 7.0`) on the disc with reversed normals, `#2C241C` emission, and back-face culling.

## Blender 5.3 API Notes / Uncertainties
Because shell execution is disabled in headless mode, the script could not be executed against Blender 5.3 directly. The following version-sensitive areas were guarded:
1. **Render engine ID**: `configure_render()` inspects `scene.render.bl_rna.properties["engine"].enum_items` and selects the first available among `BLENDER_EEVEE_NEXT`, `BLENDER_EEVEE`, and `CYCLES`.
2. **AA sample property**: `scene.eevee.taa_render_samples` (and `scene.cycles.samples`) are guarded with `hasattr` in case EEVEE Next/5.3 renames or removes `taa_render_samples`.
3. **Color mix node**: `create_mix_rgba()` checks `hasattr(bpy.types, "ShaderNodeMix")` and resolves `Factor` (`VALUE`), `A`/`B`/`Result` (`RGBA`) sockets by type rather than index, falling back to `ShaderNodeMixRGB` if absent.
4. **`ShaderNodeMapRange` & `ShaderNodeMath` (`FRACT`, `ARCTAN2`, `MULTIPLY_ADD`)**: assumed present with standard socket names (`Value`, `From Min`, `From Max`, `To Min`, `To Max`, `Result`) in Blender 5.3.
5. **`mat.use_nodes` and `mat.use_backface_culling`**: guarded with `hasattr` in case Blender 5.x deprecates or changes `use_nodes` or back-face culling flags; a `CYCLES` `Backfacing` + `Transparent BSDF` fallback is included in `make_outline_material()`.

STATUS: DONE