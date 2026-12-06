Task T108
- Hold arm & copy (rd_scenery.cpp, rd_gfx_vk.cpp, ps2_runtime.cpp): armed on /stage/... name change,
  capturing last VK or SDL classic frame into holdCopyTexId (no black clear; no copy -> present normally).
- Immediate freeze & release: removed canHoldNow wait in ps2xLevelHoldTick; 0.2 s crossfade from held
  picture to live; safety disarm/release on ineligible, stage change, shutdown, triggered, or 20 s after arm.
- Music sync (ps2_spu2_audio.cpp): declared ps2xLevelHoldActive at global scope; wallclock mixerThreadMain
  pushes silence without calling mixSpu2AudioBlock while frozen; PS2X_SPU2_GUESTCLOCK unchanged.
- Sound clocks checked: SPU2 wallclock mixerThreadMain (frozen), EeScheduler VBlankStart + ps2xSpu2GuestVblank
  + ps2xCid1Vblank (already frozen by EeScheduler with no catch-up), PS2AudioBackend (guest-driven), SDL callback.
- Water readiness (rd_water_vk.inc, rd_scenery.cpp): holdAppliedGen stored s_waterBuildGen (2) instead of
  scnGen (s_generation); fixed to store buildScnGen (and sync on layoutHash match) + log diag on timeout.
- Build/run: not executed (shell commands disabled per task instructions).
STATUS: DONE
