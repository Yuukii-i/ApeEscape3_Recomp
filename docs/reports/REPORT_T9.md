Task T9

Summary:
Implemented volumetric clouds replacing the game's flat sky/cloud textures when enabled, with per-zone sky piece hiding and F1 controls.

Changes:
- Settings & Profile:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance.h`: Added `Clouds` settings struct (`on`, `coverage`, `density`, `base`, `thickness`, `speed`, `dir`, `softness`, `tint`, `sunlight`, `hide[256]`) under `RdEnhanceSettings`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_profile.cpp`: Added `ValueType::Str` support and `clouds.*` INI keys (`clouds.on`..`clouds.hide`).
- Scenery Sky Piece Hiding & Listing:
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_lamps.h`: Added `RdSkyPieceInfo` and `ps2xScenerySkyPieces(...)`.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_scenery.cpp`: Added comma-separated case-insensitive substring matching for `clouds.hide` to hide matching scenery/actor records by patching translation Y (`+0x84u`) to `-100000.0f` and restoring original Y when disabled or on stage change; populated `s_skyPieces` and implemented `ps2xScenerySkyPieces`.
- F1 Debug Panel:
  - `PS2Recomp/ps2xRuntime/src/lib/ps2_debug_panel.cpp`: Added `"Clouds"` group with all cloud parameters, `clouds.hide` input, and `"Sky pieces"` list (name, distance, visibility) with per-piece checkbox toggling entries in `clouds.hide`.
- Volumetric Cloud Pass & Compositing:
  - `PS2Recomp/ps2xRuntime/shaders/clouds.frag`: Added half-resolution sky-only volumetric cloud raymarcher (16 steps in 3D noise slab `[base, base + thickness]`, 3-step sun lighting, silver lining, sky ambient, wind scroll, horizon fade).
  - `PS2Recomp/ps2xRuntime/CMakeLists.txt`: Added `clouds.frag.spv` and `clouds_ms.frag.spv` (`-DENH_MSAA`) shader compilation and copy targets.
  - `PS2Recomp/ps2xRuntime/src/lib/render/rd_enhance_vk.inc`: Generated tileable `64x64x64` RGBA8 3D noise texture on CPU, added half-res `R16G16B16A16_SFLOAT` cloud target/pipeline (`enhRunClouds`), updated `EnhFxUniforms` (`cloudsInfo`), `enhAnyEffect`, and bound `uCloudsTex` at binding 24.
  - `PS2Recomp/ps2xRuntime/shaders/fx_effects.frag`: Added `uCloudsInfo` and `uCloudsTex` (binding 24), compositing upsampled clouds on `s.sky` pixels before fog, bloom, and grading.

STATUS: DONE
