# Task T20: fix 3 compile errors in the water splash pipeline (T19)
First read docs/tasks/COMMON.md, then do this. Report: docs/reports/REPORT_T20.md, task id T20. Tiny task.
Build errors, all at rd_water_vk.inc lines ~1435-1436 (the `buildPipe(sVert, sFrag, s_water.splashPipeLayout, s_vk.colorFormat,
s_vk.depthFormat, samples, false, true, s_water.splashPipeline, true)` call for the splash droplet pipeline):
  'colorFormat' is not a member of RdVkState; 'depthFormat' is not a member of RdVkState; 'samples' undeclared identifier.
RdVkState (rd_gfx_vk.cpp ~line 397) has no such members. Look at how the other water pass pipelines in the same function call
buildPipe (the water surface / foam / ripple pipelines created just above) and pass exactly the same colour format, depth format
and sample-count arguments (e.g. the formats/sample variable those calls use, or the real member names such as the scene
colour format and `s_vk.msaaSamples`). Make the splash pipeline compatible with the render pass/attachments it is drawn in
(same formats and sample count as the pass it executes in). Then re-read your T19 code once for similar mistakes (names that do
not exist in RdVkState/RdWaterVkState, uniform struct sizes vs. the shader's std140 block, descriptor binding numbers).
