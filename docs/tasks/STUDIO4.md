# Task STUDIO4 - TV/radar captures: one private copy per capture (no mixed tiles)

Implement this now. Write your report to docs/REPORT.md. Use ONLY file read and file edit tools; NEVER run any
terminal/shell command. DO NOT build, DO NOT run the game, DO NOT commit. Edit only
PS2Recomp/ps2xRuntime/src/lib/gs/ps2_vk_gs_backend.cpp (no header). Mark new lines // FIX-STUDIO4.

## Ground truth
- STUDIO2/2b/3 work for speed (log play_1222_0125: [syncv] d1 = 60, syncs 0, every capture served).
- Bug (user screenshots): with the monkey radar open, the TV screen and the radar preview show 64x32-pixel
  blocks (GS pages) of each other's picture. Cause [INFERRED from code]: the game renders the TV picture and the
  radar picture into the SAME VRAM pages (sbp 0) at different moments of the frame and reads each back with its
  own local->host transfer (different capture keys). syncPagesCapture (FIX-STUDIO2) copies every key into the
  same cap_ offsets (cap_ offset = VRAM offset), and on completion writes them into the shared host_ mirror.
  Whichever copy landed last wins, page by page (the stillDirty filter makes it partial), so a key is served
  pages captured for the other key.

## What to build
1. Give every capture key its own slot in cap_: CapState gets `uint32_t slotBase` (in 8192-byte pages),
   `std::vector<uint32_t> pageList` (the VRAM pages copied, in order) and `std::vector<uint8_t> data` (the
   key's last finished capture, pageList.size()*8192 bytes). Slots are handed out once per key from page 0
   upward, kSlotPages = 64 pages each (cap_ has 512 pages => at most 8 keys). A key that needs more than 64 pages,
   or a 9th key, uses plain syncPages(dirty,1) (old behaviour).
2. Recording (STUDIO2 step c): copy region i = VRAM page pageList[i] -> cap_ page (slotBase + i). Record ALL
   pages of `need` (not only dirty ones), so the slot always holds a complete picture of that moment.
3. Completion (step b): copy cap_ slot pages into st.data (do NOT touch host_ here). st.haveData = true.
4. Serving (the `return false` case, and also right after a completion in the same call): for every page in
   `need` that is currently set in gpuColor_|gpuZ_ (host_ is stale there anyway), memcpy the matching page from
   st.data into host_ before returning. Pages not GPU-dirty keep host_ (it is newer and authoritative). Do not
   change gpuColor_/gpuZ_ or call publishGpuDirtyMask.
5. First capture of a key (!haveData) keeps the synchronous path. The >3-presents forced sync stays.
6. If need's page set for a key changes (different pageList), treat it as a new capture (re-record, sync once).
7. Keep the [l2h] line; add `keys=%u` (number of keys with a slot).

## Acceptance (Claude + user)
- With the radar open in the studio, neither the TV screen nor the radar preview shows tiles of the other.
- [syncv] still d1 near 60, [l2h] syncs <= 5 per second.

## How to finish (always, also after errors)
If an error or limit stops you, resume and finish. As your very last action overwrite docs/REPORT.md: first line
`Task STUDIO4`, last line exactly `STATUS: DONE` or `STATUS: BLOCKED - <one line why>`. Never write a STATUS line
earlier. Then end your chat reply with exactly `=== TASK STUDIO4 FINISHED ===` (or `=== TASK STUDIO4 BLOCKED ===`)
on its own line.
