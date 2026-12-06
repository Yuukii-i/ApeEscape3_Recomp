Task T111
Implemented per-area true darkness mode (`dark.on=0`, `dark.strength=0.06`, `dark.color=0.35,0.45,0.8`, `dark.keepbright=1.0`).
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: added `RdEnhanceSettings::Dark`.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: added `dark.on/strength/color/keepbright` to `kFields`.
- `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: added F1 "True darkness" group controls.
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp`: enabled `enhRecordAdditive` when `dark.on` so 3D additive draws are recorded into `s_vk.additiveDraws` before `ps2xEnhanceApply` (HUD/2D draws run after it).
- `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: added `darkParam`/`darkColor` uniforms (`std140` `static_assert` updated to `618 * 4`), `enhRunAddMask` depth-tested additive mask pass at binding 27, and gated `enhAnyEffect`.
- `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: when `dark.on=1`, world pixels get normal-shaped cold silhouette (`uDarkColor * uDarkParam.y`) + trace luminance, un-dimmed lamp light, and `uAddMask * dark.keepbright`; sun/form/bounce/fog are gated on `!darkOn` while sky keeps `world.sky`. `dark.on=0` is unchanged.
- `logs/enh_try/halloween_a.ini`: added `dark.on=1`.
- Investigation (T112): LEVEL draws CANNOT be told apart from characters/opaque 3D props in `rd_gfx_vk.cpp` / `rd.frag`. Both use generic `drawArrays`/`drawIndexed` (`rd_gfx_vk.cpp:4265,4292`) with `uMode2d=0`, `uVpB[3]>0.5`, `depthTest=1`, `depthMask=1`, `uTex!=0`, `uTfx=0` (`rd.frag:51-63`), and no object/draw-type tag exists. Use the alternative: `RdScenery` (`rd_scenery_decode.h:10-48`) already decodes world `positions`, `indices`, `uvs`, `triTex`, and unlit `RdSceneryTexture::rgb`, which can be rendered at matching scene depth.
STATUS: DONE