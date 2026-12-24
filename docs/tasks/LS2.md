# LS2: loading screen with running silhouettes, engine part (implement now)

Plan and look: docs/tasks/LS1.md. Mark every change `// FEAT-LS2`. Edit .cpp files and one line of CMakeLists.txt only: NO header edits
(use `extern` declarations). Do NOT build, run the game, or commit. All engine paths are under PS2Recomp/ps2xRuntime/src/lib/.

## Facts (read in the code)
- Main loop: ps2_runtime.cpp ~10100 `shouldPresent`. No new game frame = no present (only every 250 ms), so a blocked game freezes the window.
  A present path without ps2xRdDraw exists at ~11045-11070 (beginFrame, clearScreenBuffers, m_debugUiDrawCallback, endFrame, ps2xSdlForcePoll).
- The ImGui frame is made in ps2_debug_panel.cpp `PS2DebugPanel::draw` (~3245); it returns early when nothing is visible (~3265).
- ImGui is 1.92.7: a user texture = `ImTextureData` + `ImGui::RegisterUserTexture` (imgui_internal.h), RGBA32 only. The Vulkan backend waits for
  the queue once PER TEXTURE upload, so use ONE texture for everything. Set UpdateRect + SetStatus(ImTextureStatus_WantUpdates).
- Character change: dev/dev_console.cpp devConsoleRunReload (accepted at the "[reload] start" log, ~2019; failure at "error: not queued", ~2103;
  chosen `kWhoRoster[who].name`, else ps2xCurrentWho). New scene starts in devConsoleSceneStartWrapper where s_reloadQueuedObj is cleared.
  The new area runs at the first FRESH devConsoleAreaUpdateWrapper call after that.
- Pictures: mods/loading/<runner>_<gadget>.lsp and <runner>_<gadget>_fx.lsp. Runners kei, yumi, spike, jimmy, ape; gadgets none, net, club,
  slingshot, radar, hoop, car, flyer, swim (ape: none, net). No _fx file for spike/jimmy = use kei's.
  Format, little endian: 'LSP1', u32 channels (1 = white with this alpha; 4 = straight RGBA), u32 w, h, frames, f32 loop seconds,
  f32 pixels per unit, f32 footX, f32 footY, then frames x (u32 offset from file start, u32 size), then raw deflate data per frame.
  Raw deflate: find what the project already links (raylib DecompressData is raw deflate); add no library.

## Write: new file dev/loading_screen.cpp (add to CMakeLists.txt next to char_select.cpp)
- `void ps2xLoadScreenBegin(const char *hero)`, `ps2xLoadScreenSceneStarted()`, `ps2xLoadScreenAreaRunning()`, `ps2xLoadScreenCancel()`: called from the
  guest thread; cheap, thread-safe, no file work there.
- `bool ps2xLoadScreenActive()` (atomic; true from Begin to the end of the fade-out), `void ps2xLoadScreenNoteFrame()` (a new game frame was presented),
  `void ps2xLoadScreenDraw()` (inside an ImGui frame, on ImGui::GetForegroundDrawList()).
- Timing: background fades in over 0.12 s. Leave when AreaRunning was seen after SceneStarted AND 3 new game frames came after it AND 1.5 s have passed
  since Begin; then fade out 0.25 s. Give up (fade out + log) after 15 s. Begin while active = ignored.
- Env PS2X_LOADSCREEN=0 = off (Begin does nothing). mods/loading missing or a file bad = one log line, no cover at all.
  PS2X_LOADSCREEN_SCENE=chase|chased|solo and PS2X_LOADSCREEN_GADGET=<name> force choices for tests (ignore the cooldown when forced).
- Scene choice (std::mt19937, random_device seed). Type: chase, chased, solo, equal chance; chase/chased have one or two heroes, equal chance.
  Boy hero = `hero` if spike* or jimmy (`spike_ae2` = spike), else kei. Girl hero = yumi. One hero = either, equal chance.
  chase: each hero none/net/club/slingshot/radar, ape none. chased: ape net, each hero none/club/slingshot/radar. solo: any of the nine.
- Cooldown: animation = hero + gadget (ape excluded). Remember the sets of the last 4 loading screens; none of those may be picked. If a type has no free
  choice, take another type (solo always has one).
- A worker thread loads the chosen files and inflates the frames needed next; the draw thread only copies ready pixels. Never block the draw thread on
  disk. Runners appear (0.12 s fade) as soon as their first frame is ready. Free all of it after the fade-out; keep the texture object.
- Texture: at most 6 pictures (3 runners + 3 effects) shelf-packed into one RGBA32 texture, 1 px gap, created at the size needed (max 4096).
- Clock: seconds since Begin (steady_clock). Frame = floor(frac(t / loop + phase) * frames); runner and its effect: same t and phase, measured
  against the EFFECT loop so the steps stay in time (runner frame = floor(frac(t' / runnerLoop) * n), t' = t + phase * effect loop).
- Layout, H = window height, s = H / 720: background (44,42,46) over the whole window; ground line at H - 60 s; 8.6 s pixels per model unit; x below is
  measured from the window centre in units of s: chase two heroes -245, 0, ape 280; chase one hero 0, ape 290; chased ape -150, heroes 110 and 310;
  chased one hero 140; solo 0 (swim 100). Two heroes: random order. Each runner sways x += A*sin(2pi*(t/6.4 + q)), A = 18 (ape 34), q random.
  Phase random for each runner. If the window is narrower than 4:3, scale s by (W/H)/(4/3).
- Draw order: background, ALL effects, then ALL runners. Pictures keep their size: scale = 8.6 s / pixelsPerUnit; foot at (x, ground).
- Log: `[load] begin scene=chase kei+net yumi+none ape+none`, `[load] first picture ms=..`, `[load] end ms=.. guest_ms=.. frames=.. worst_gap_ms=..`
  (frames and worst gap between Draw calls while active: this proves the window kept moving).

## Hook up
- ps2_runtime.cpp: OR into shouldPresent: ps2xLoadScreenActive() and >= 15 ms since the last present. When active, no new game frame and
  rdgfx_vk::active(): take a short present path like ~11045-11070, BEFORE the game drawing branches, without touching frame-pacing or
  frame-generation state. New game frame: normal path (the cover is drawn on top) + ps2xLoadScreenNoteFrame().
- ps2_debug_panel.cpp: do not return early while ps2xLoadScreenActive(); call ps2xLoadScreenDraw() just before ps2xSdlImGuiEndFrame (SDL only).
- dev_console.cpp: Begin at "[reload] start", Cancel on "not queued", SceneStarted and AreaRunning at the places above.
- With the screen off or idle, behaviour and cost must be exactly as today (one atomic read per loop).

## How to finish
Write docs/tasks/REPORT_LS2.md (<=30 lines: files and line ranges, anything you had to decide, doubts), first line `Task LS2`, last line
`STATUS: DONE` or `STATUS: BLOCKED - <why>`.
