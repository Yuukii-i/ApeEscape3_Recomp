# Task T9: volumetric clouds replacing the game's flat cloud textures
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T9.md, task id T9.
The game's clouds are low-res white textures on sky geometry. Replace them with our own soft stylised clouds.
1. Identify and hide the game clouds like the water hide in rd_scenery.cpp (writing -100000.0f to the record's matrix
   translation y, restored when off). Zone ini key `clouds.hide=a,b,c` (comma list, case-insensitive name substring match,
   parsed in rd_enhance_profile.cpp). Add an F1 "Sky pieces" list (name, distance, visible) with a checkbox per piece that
   adds/removes it from the hide list, so the user can find the cloud pieces by clicking.
2. Cloud pass drawn only on sky pixels (depth == sky depth, as the water pass uses `kSkyDepth`): ray from the camera into a
   cloud slab (clouds.base, clouds.thickness) with 12-24 steps of 3D noise (tileable 3D RGBA8 noise generated at startup on
   the CPU, 64^3), soft density, light by the sun direction (cheap 3 step march toward the sun), silver lining, colour from the
   sky colour/ambient, wind scroll (clouds.speed, clouds.dir). Fade near the horizon into the sky. Render at half resolution
   and upsample with the existing fullscreen helpers, composited before DoF/bloom.
3. Settings: clouds.on (default 0), clouds.coverage, clouds.density, clouds.base, clouds.thickness, clouds.speed,
   clouds.softness, clouds.tint (Float3), clouds.sunlight. F1 group "Clouds". Zones without it behave as before.
