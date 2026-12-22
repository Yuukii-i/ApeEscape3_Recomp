Task T224

Not built or run. No .h touched.

## Touched (all FEAT-T224)
- shaders/cs_soft.frag (new): 13-tap 1D Gaussian over +-2.5 sigma, linear sampling, UV clamped to the viewport, RGBA8 half-res target.
- shaders/cs_soft_comp.frag (new): rgb = mix(picture, blurred, clamp(soft*1.5, 0, 0.9)); alpha = current pixel's; outside viewport unchanged; no depth.
- CMakeLists.txt: two SPIR-V rules (~917-932), DEPENDS list (~1069) and copy list (~1074). Nothing else.
- src/lib/render/rd_csblur_vk.inc:
  CsSoftUniforms + soft members in RdCsBlurState (top); s_csbSoftPct and MBLUR default 50 -> 80; PS2X_CS_SOFT env and the optional
  third live-file number; csBlurFreeSoft + csBlurBuildSoft (before csBlurEnsureResources), called at the end of it;
  soft block in csBlurDraw after the history copy and before the final depth barrier; `soft=` in the log line.

## Behaviour
- Order per call: motion/history pass -> history copy (sharp, as before) -> soft block: copy colour into copyImg (written a second time,
  UNDEFINED->DST->SHADER_READ) -> horizontal pass (copyImg -> half[0], downsample) -> vertical pass (half[0] -> half[1]) -> composite
  into the colour target (dofRenderQuad with useMsaa/resolveView, keepAttachmentLayout, same as the main pass).
- Runs on reused frames too. soft = 0: none of it is recorded and T222 behaves as before.
- sigma = soft * 0.008 * viewport height (full-res px). The half images start UNDEFINED (layout tracked in softLayout[], reset on free).
- Own descriptor pool: 3 sets per slot (H, V, composite) x frames in flight; pool = 3n sets, 3n UBO, 4n samplers. UBOs per slot and pass.
- Exit state matches T222: colour/resolve in COLOR_ATTACHMENT, depth restored by the existing barrier, invalidateCommandBufferState as before.
- If soft resource creation fails: logged once, softFailed set, motion/history pass continues.

## Deviations
- None from the spec. cs_soft.frag takes UVs from gl_FragCoord * halfTexel so the same shader serves both blur passes.
- Soft resources are created with the main ones even when soft = 0 (a few MB of half-res images).

## Doubts
- Nothing compiled. Check `half`-named identifiers (I used halfT) and the unused-variable warnings.
- MSAA composite path mirrors the main pass but is untested.
- Soft is applied to the whole target including outside the 3D viewport only through the shader's viewport test (outside = unchanged).

STATUS: DONE
