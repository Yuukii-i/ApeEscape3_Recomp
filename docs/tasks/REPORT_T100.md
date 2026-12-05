Task T100
Implemented PS2X_READY_LOG=1 ready-probe logging under PS2Recomp/ps2xRuntime/src/lib/render/ (no .h edits, no behaviour changes, not compiled/run due to no-shell constraint).
- rd_scenery.cpp: shared steady clock & ps2xReadyLog*; ev=name on per-frame readStageName change; ev=data 100ms poll (1000ms publish preserved); ev=ready item=scenery_publish; ev=seaoff on first non-foam sea Y-hide.
- rd_gfx_vk.cpp: ev=view3d resume/stop transitions (batches/tris); ev=pipe (>2ms within 10s of entry) wrapping vkCreateGraphicsPipelines/vkCreateComputePipelines.
- rd_scenery_vk.inc: ev=ready for scenery_gpu, shadow_sun, shadow_far, shadow_char.
- rd_enhance_vk.inc: ev=ready for effects_on and gloss_stage.
- rd_water_vk.inc: ev=ready for water_build_start/done, water_map_applied, water_ocean, water_obstacle, water_tex, water_ripple, water_foam, water_splash; ev=seaon on first clipmap water draw.
- rd_bounce.cpp & rd_relief_vk.inc: ev=ready for bounce and relief. Replacement textures (rd_texture.cpp) scan once globally, not per level.

(a) Original sea suppression (rd_scenery.cpp ps2xSceneryTick): requires !stageChanged, ps2xEnhanceOn(), (ps2xHideGameWater() || settings.water.on), non-null published scenery with matching water record name, and !wp.isFoam && !isSteepWaterPiece(wp.piece); writes -100000.0f to record+0x84u.
(b) Frame-dependent effect work (would stall if frozen): ps2xSceneryTick (detects stage name, patches RDRAM water/cloud Y); all Vulkan GPU uploads, shadow maps (plus guest caster collection), relief build, gloss upload, pipeline creation, and even spawning/feeding background workers (waterBuildThread, oceanFft, obst, waterTexGen, bounce) are triggered from enhStage/waterDraw on the render thread. Only rd_scenery's workerLoop runs autonomously on a 1000ms timer once s_rdram is set.
STATUS: DONE
