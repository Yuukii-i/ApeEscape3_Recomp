Task T223

Not built or run.

## Change (FIX-T223)
- shaders/dof_coc.frag: uniform block now ends `vec4 uHybridInfo; vec4 uHybridOps[33];` (same as dof_comp.frag); hybridWeight()
  replaced with the op-order version (kind 0 MASK sets A, 1 C44 folds A, 2 FIX folds val). main() untouched.
  The old block (Info + Masks[16] + Comps[16] + Comp44) read y/z counts that dofDrawHybrid leaves at 0, so weight was always 0.

## Block check against C++ DofUniforms
- dof_gather.frag, dof_smooth.frag, dof_focus.frag: members up to uExtra match the C++ offsets (mat4, 8 vec4). The members they
  read (uViewport, uTarget, uHalfTarget, uParams.w, uExtra.x, uFocusParam) all sit before the changed region: no wrong offset.
- Stale but unused: gather/smooth still declare uHybridInfo, uHybridMasks[16], uHybridComps[16] (never read);
  dof_focus declares fewer members (fine). Left as they are.

## Spread check (w = 1 background, 0 character), by code reading
- dof_gather: centre = character (coc 0): background samples have sampleCoc > centerCoc, so effCoc = max(0,0) = 0, reach = 0:
  nothing leaks onto the character. Centre = background (coc 1): character samples have coc 0, reach 0 beyond ~0.5 px: they are
  not smeared in; background samples (coc 1) contribute with reach up to halfMaxRadius. OK.
- dof_smooth: weights by exp(-|dCoc| * 6), so the character/background edge is not mixed. OK.
- dof_comp: blend = w * smoothstep(0.5, 2, w * maxBlurPx): w = 0 keeps the sharp pixel. OK.
- Other places that can zero the spread: radius = uParams.w% of viewport height (kHybridBlurPct 1 / 2 / 3.2 %); dofDrawHybrid
  sets params[3] but not params[0]; hybrid CoC does not use params[0], so no problem. If the `levels` input is 0 it is clamped to
  level 1 (1 %), so the spread is small but nonzero. Nothing else found; no redesign.

STATUS: DONE
