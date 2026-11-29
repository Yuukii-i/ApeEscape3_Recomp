Task SE13

## Fix (`PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp`, `// FIX-SCN21`)
1. **Which of the two sets ends up visible**:
   - In `rd_view.cpp:3715-3748`, `candBatches` (`g_rdGpu.drawBatches`) is built by iterating `g_rdGpu.activeOrder[0..ring3dCount-1]` (oldest slot to newest slot) and appending every `RdBatch` whose `kickSerial` is in `chosen2d.mainRanges`.
   - In `rd_view.cpp:5983-6000`, the 3D draw loop executes `g_rdGpu.drawBatches` in that chronological order, interleaving `draw2dUntil(batch.kickSerial, false)` (which executes any 2D colour/depth clears whose `afterSerial` precedes that batch). Thus the **newer** game frame (latest in draw order) overwrites/clears the older one and is what ends up visible in the colour and depth buffers when `ps2xEnhanceApply(f)` runs at line 7820.
2. **Camera choice**:
   - Computed `s_camVotes` (with `sum` and `lastIdx` = index of last batch in `g_rdGpu.drawBatches`) before caster filtering and `ps2xEnhanceApply`.
   - "Major" cameras are those with `v.sum * 2ull >= camMaxSum` (>= 50% of the largest index sum). Among major cameras, `chosenCamHash` selects the one with the largest `lastIdx` (latest in draw order). Small second views (< 50%) cannot win.
3. **Casters**:
   - In the `s_casterScratch` loop (`rd_view.cpp:7726-7741`), any caster batch whose `camHash != chosenCamHash` AND belongs to another major camera (`v.sum * 2ull >= camMaxSum`) is skipped, preventing stale-frame characters from being drawn into the shadow maps twice. Non-major camera casters are kept as before.
4. **Consumers of this frame's camera**:
   - `f.camera` in `RdEnhanceFrame` (`rd_view.cpp:7809`, updated from `ps2xSceneryLookupLeanCamera(chosenCamHash, bestCam)`): feeds **effects** (`enhApplyEffects` -> `enhBuildFxUniforms`), **character shadow maps** (`sceneryUpdateCharMap`), **motion vectors / frame-generation inputs** (`enhGenerateMotion` in `enhStage` and `enhFsrFrame` in `enhanceApply`), and **debug views 1/2/4/5/6**. All of these automatically receive the updated `chosenCamHash` camera.
   - `g_rdGpu.camera` itself is only used to initialize `candCamera` (`line 3709`), initialize `f.camera` (`line 7701`), and check `mismatched` (`line 7808`); left unchanged because `f.camera` already overrides it for all consumers.
5. **1/s logging while Enhanced**:
   - Logs `[twoframe] comps=%u two=%u notlast=%u` at most once per second while `ps2xEnhanceOn()` is true (`comps` = compositions with votes, `two` = `majorCount >= 2`, `notlast` = `chosenCamHash != oldBestHash`).

## Report only (why two frames land in one composition)
- **Cause**: `vu1_func.inc` calls `ps2xRdPublishLean()` per VU1 flush/frame (`rd_view.cpp:1959`), appending a slot with `[sMin, sMax]` to the 3D ring. Separately, the GS thread publishes 2D frames (`chosen2d`) with `chosen2d.mainRanges`. In `rd_view.cpp:3715-3748`, `needRealign` collects *all* 3D slots whose `kickSerial` intersects `chosen2d.mainRanges` into a single `candBatches` vector. Whenever `chosen2d.mainRanges` spans two VU1 flushes (before a 2D flip/clear boundary), both game frames' 3D batches are appended into the same composition.
- **Does it happen with Enhanced off?** **Yes** — `needRealign` and `g_rdGpu.drawBatches` run unconditionally regardless of `ps2xEnhanceOn()`.
- **Cost of fixing at the source**: Splitting or discarding `mainRanges` / 3D slots at clear boundaries inside `chosen2d` or forcing 1:1 lockstep between `ps2xRdPublishLean` and GS 2D frames risks dropping legitimate multi-pass 3D sub-batches or stalling/desynchronizing the async VIF1/GS ring (`FEAT-RD13`/`FEAT-RD34`).

## Checks
- `Select-String` on `rd_view.cpp`: verified all SE13 variables (`s_camVotes`, `chosenCamHash`, `hasChosenCam`, `camMaxSum`) are declared before use and match types/signatures.
- `cl /nologo /c /EHsc /std:c++17 ... rd_scenery.cpp rd_scenery_decode.cpp`: exit code 0. (`rd_view.cpp` requires Vulkan/SDL/ImGui headers from the CMake build tree, outside the sandbox.)

STATUS: DONE
