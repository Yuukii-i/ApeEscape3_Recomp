Task T103
- PS2Recomp/ps2xRuntime/src/lib/render/rd_water_vk.inc: moved WaterCacheKey128 (with template feedVal), WaterCacheHeader, and waterCacheHashGrids from the s_waterBuildThread lambda to anonymous namespace scope before waterEnsureGeometry(), resolving MSVC C2951/C2892/C1506.
- Checked all five T102-modified files (rd_water_vk.inc, rd_bounce.cpp, rd_scenery.cpp, rd_enhance_vk.inc, rd_gfx_vk.cpp): no other local-class templates, missing includes, or use-before-declaration issues found.
- No .h files edited, no shell commands run, no behaviour changed.
STATUS: DONE