Task T106
File: PS2Recomp/ps2xRuntime/src/lib/render/rd_gfx_vk.cpp
Removed forward declarations of createTexture2DInternal and drawTextureOverlay from inside the anonymous namespace (former lines 818-822).
Moved both forward declarations outside the anonymous namespace directly into namespace rdgfx_vk after `} // namespace` (lines 2747-2751), before active() and first use.
Verified definitions at lines 4263 and 4744-4747 match signatures with no default arguments, and no other declarations remain in any anonymous namespace.
Not built (shell disabled).
STATUS: DONE
