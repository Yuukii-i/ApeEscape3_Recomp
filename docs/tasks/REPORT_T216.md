Task T216

Edited only PS2Recomp/ps2xRuntime/src/lib/render/rd_view.cpp (all lines marked // FIX-T216). Not built or run.
- Added static s_nfDirOn (env PS2X_RD_NFTRIM_DIR, default ON, "0" = old behaviour) before s_nfStartOn (~line 7732).
- In the NFTRIM block, after lastCopy/prevCopy are found: dirOk is true unless s_nfDirOn and the pairs differ.
  Condition: (lastCopy.frame & 0x1FF) == (prevCopy.frame & 0x1FF) && ((lastCopy.tex0 & 0x3FFF)/32) == ((prevCopy.tex0 & 0x3FFF)/32).
- The trim (n2d = lastCopy, startIdx) is now `if (prevCopy < lastCopy && dirOk)`. If the pairs differ, the trim is skipped this frame.

STATUS: DONE
