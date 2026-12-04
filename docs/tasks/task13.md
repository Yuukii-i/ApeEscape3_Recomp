# Task T13: fluffy snow with trails and reactive sand
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T13.md, task id T13.
Make the ground react to the character: footprints/trails in snow and sand. Needs the character position (see how the DoF
"character" focus mode gets it, and the T6 ripple window if it exists).
1. Trail height field: 1024x1024 R16F texture over a 600 unit window that follows the character (snap to texel, content
   re-aligned when scrolling), written each frame with a soft stamp at the feet (stronger when moving), slow recovery (sand
   relaxes quicker, snow stays longer). Use a small fullscreen pass like the water pass.
2. Per zone `ground.type` (0 none, 1 snow, 2 sand) plus a colour mask (snow = bright low saturation, sand = tan warm;
   settings ground.mask* thresholds so each level can be tuned). Apply only on masked up-facing pixels (normal from depth in
   fx_effects.frag) near the character window.
3. Shade the trail as a depression (darker rim lit from the sun direction, slight blue in snow); fluffy snow: soft sparkle noise
   and subtle brightening in light; a few kicked up particles at the feet only if a particle path already exists.
   Settings ground.depth, ground.recover, ground.size, ground.sparkle.
4. Default off; F1 group "Ground reaction".
