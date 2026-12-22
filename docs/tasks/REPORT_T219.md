Task T219
Added PS2X_RD_DUMP2D probe in rd_view.cpp (inside the T218 scope-exit guard). Emits [t219] per 2D batch and [t219f] per dumped frame. Not built.
STATUS: DONE

T219b: added F10 trigger (own counter g_t219bKeys copied from the T166 counter, which is consumed/reset to 0 at the exchange near line 1811; so a direct read would miss it). 3 frames dumped per press, max 5 presses, [t219f] key=1. cutByte trigger kept. Not built.
STATUS: DONE

T219c: F10 counter now consumed at the top of csLogFrame (before the csLogEnabled return) into g_t219bKeys and g_t219cPend; the T166 markFlicker read uses g_t219cPend. Old fetch_add removed. csLogFrame is called unconditionally at ~13089 (end of frame) and ~7284 (no-composition path). Not built.
STATUS: DONE
