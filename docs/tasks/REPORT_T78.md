Task T78

Changes applied to `tools/cookie3d/render_cookie.py`:
1. Colour management in `configure_render`:
   - Removed the `bl_rna.properties[...].enum_items` guards for `display_device`, `view_transform`, and `look` (dynamic OCIO enums where `enum_items` only exposes `['NONE']`).
   - Assigned `scene.display_settings.display_device = "sRGB"` and `scene.view_settings.look = "None"` inside `try/except TypeError`.
   - Assigned `scene.view_settings.view_transform = "Standard"` directly, printed the resulting `display_device` and `view_transform`, and added a `RuntimeError` check if `scene.view_settings.view_transform != "Standard"`.
   - Kept the existing `pixels_to_blender_image` sRGB byte-image setup and T77 texture colours unchanged.
2. Turned-frame yaw angles in `FRAMES`:
   - Updated `t1` yaw from `45.0` to `34.5` degrees (targeting ~255 px outline-inclusive alpha width).
   - Updated `t2` yaw from `66.0` to `57.5` degrees (targeting ~180 px outline-inclusive alpha width).
   - Kept `front` (`0.0`) and `edge` (`90.0`) unchanged.

Verification:
- Verified updated lines in `tools/cookie3d/render_cookie.py` via `read_file`.
- Blender headless render was not executed here because shell/terminal commands are disabled in this mode.

STATUS: DONE
