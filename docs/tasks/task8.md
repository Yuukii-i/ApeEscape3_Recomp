# Task T8: fog presets and fog resolution
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T8.md, task id T8.
Existing: volumetric fog (shaders/fog_integrate.frag, fog_light.frag, settings in rd_enhance.h "fog"/"volfog").
1. Add `fog.preset` (Int) with named presets that set the existing fog settings in one click (button row + combo in F1;
   a preset is applied into the working settings, then the user can tweak and save): Clear beach (thin, bright, soft sun
   shafts), Bay mist (low pale mist hugging the water), Halloween (thick low fog, dim cold purple-green light, dark horizon),
   Mountain cloud sea (dense white layer below a height, clear above, seen from above it is a flat cloud-sea top).
   Use height-based density (add fog.height, fog.heightfalloff if missing) so layers work.
2. Fog resolution: setting fog.res (0 half, 1 third, 2 quarter, 3 full) for the raymarch buffer size plus fog.steps (8..64)
   and temporal blue-noise jitter + reprojection blend if not already there; avoid banding.
3. Show the fog pass GPU time in the existing perf display if it has per-pass timings.
