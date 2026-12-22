//! Flat dark look and the few custom widgets (media buttons, thick slider, toggles).

use eframe::egui::{self, Color32, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

pub const BG: Color32 = Color32::from_rgb(24, 24, 24);
pub const PANEL: Color32 = Color32::from_rgb(32, 32, 34);
pub const ROW_A: Color32 = Color32::from_rgb(30, 30, 32);
pub const ROW_B: Color32 = Color32::from_rgb(36, 36, 38);
pub const HOVER: Color32 = Color32::from_rgb(46, 50, 62);
pub const TRACK: Color32 = Color32::from_rgb(56, 56, 60);
pub const BTN: Color32 = Color32::from_rgb(52, 52, 56);
pub const BTN_HOVER: Color32 = Color32::from_rgb(68, 68, 74);
pub const ACCENT: Color32 = Color32::from_rgb(30, 110, 255);
pub const TEXT: Color32 = Color32::from_rgb(224, 224, 228);
pub const DIM: Color32 = Color32::from_rgb(140, 140, 148);
pub const ERR: Color32 = Color32::from_rgb(255, 110, 100);
pub const DARK_LIGHT: Color32 = Color32::from_rgb(50, 52, 60);
pub const LIGHT_ON: Color32 = Color32::from_rgb(120, 190, 255);
pub const CELL_PLAY_LO: Color32 = Color32::from_rgb(30, 74, 150);
pub const CELL_PLAY_HI: Color32 = Color32::from_rgb(65, 155, 255);
pub const CELL_MUTE_STROKE: Color32 = Color32::from_rgb(175, 55, 55);
pub const CELL_FILL: Color32 = Color32::from_rgb(46, 155, 86);
pub const CELL_SILENT: Color32 = Color32::from_rgb(28, 28, 32);
pub const LOOP_MARK: Color32 = Color32::from_rgb(240, 180, 40);

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

pub fn setup_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.extreme_bg_color = Color32::from_rgb(18, 18, 20);
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT;
        v.widgets.inactive.bg_fill = BTN;
        v.widgets.inactive.weak_bg_fill = BTN;
        v.widgets.hovered.weak_bg_fill = BTN_HOVER;
        v.widgets.hovered.bg_fill = BTN_HOVER;
        v.widgets.active.weak_bg_fill = ACCENT;
        let r = egui::CornerRadius::same(5);
        v.widgets.inactive.corner_radius = r;
        v.widgets.hovered.corner_radius = r;
        v.widgets.active.corner_radius = r;
        v.widgets.noninteractive.corner_radius = r;
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        for (ts, f) in s.text_styles.iter_mut() {
            match ts {
                egui::TextStyle::Body | egui::TextStyle::Button => f.size = 15.0,
                egui::TextStyle::Monospace => f.size = 14.0,
                _ => {}
            }
        }
    });
}

#[derive(Clone, Copy)]
pub enum Icon {
    Play,
    Pause,
    Stop,
    Back,
}

/// A big flat button with a drawn icon (so it does not depend on font glyphs).
pub fn icon_button(ui: &mut Ui, icon: Icon, size: egui::Vec2, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if active { ACCENT } else if resp.hovered() { BTN_HOVER } else { BTN };
    ui.painter().rect_filled(rect, 6.0, fill);
    let c = rect.center();
    let s = rect.height().min(rect.width()) * 0.26;
    let col = Color32::WHITE;
    match icon {
        Icon::Play => {
            ui.painter().add(Shape::convex_polygon(vec![pos2(c.x - s * 0.7, c.y - s * 1.1), pos2(c.x - s * 0.7, c.y + s * 1.1), pos2(c.x + s * 1.1, c.y)], col, Stroke::NONE));
        }
        Icon::Pause => {
            let w = s * 0.7;
            ui.painter().rect_filled(Rect::from_center_size(pos2(c.x - s * 0.55, c.y), vec2(w, s * 2.2)), 1.5, col);
            ui.painter().rect_filled(Rect::from_center_size(pos2(c.x + s * 0.55, c.y), vec2(w, s * 2.2)), 1.5, col);
        }
        Icon::Stop => {
            ui.painter().rect_filled(Rect::from_center_size(c, vec2(s * 1.9, s * 1.9)), 2.0, col);
        }
        Icon::Back => {
            let st = Stroke::new(2.5, col);
            ui.painter().line_segment([pos2(c.x + s * 0.5, c.y - s), pos2(c.x - s * 0.5, c.y)], st);
            ui.painter().line_segment([pos2(c.x - s * 0.5, c.y), pos2(c.x + s * 0.5, c.y + s)], st);
        }
    }
    resp
}

pub fn text_button(ui: &mut Ui, text: &str, size: egui::Vec2, highlight: bool, enabled: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let fill = if highlight { if resp.hovered() { Color32::from_rgb(60, 130, 255) } else { ACCENT } } else if resp.hovered() { BTN_HOVER } else { BTN };
    ui.painter().rect_filled(rect, 6.0, fill);
    let g = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(16.0), Color32::WHITE);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, Color32::WHITE);
    resp
}

/// Two-way switch: left = Normal (false), right = Crouch (true). `changed()` is set on a click.
pub fn segmented(ui: &mut Ui, crouch: &mut bool, size: egui::Vec2) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    ui.painter().rect_filled(rect, 6.0, BTN);
    let half = rect.width() / 2.0;
    let left = Rect::from_min_size(rect.min, vec2(half, rect.height()));
    let right = Rect::from_min_size(pos2(rect.min.x + half, rect.min.y), vec2(half, rect.height()));
    let sel = if *crouch { right } else { left };
    ui.painter().rect_filled(sel.shrink(2.0), 5.0, ACCENT);
    for (r, t) in [(left, "Normal"), (right, "Crouch")] {
        let g = ui.painter().layout_no_wrap(t.to_string(), egui::FontId::proportional(15.0), Color32::WHITE);
        ui.painter().galley(r.center() - g.size() / 2.0, g, Color32::WHITE);
    }
    if resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let want = p.x > rect.center().x;
            if want != *crouch {
                *crouch = want;
                resp.mark_changed();
            }
        }
    }
    resp
}

pub fn toggle_button(ui: &mut Ui, rect: Rect, text: &str, on: bool, dimmed: bool) -> Response {
    let resp = ui.interact(rect, ui.id().with(("toggle", text, rect.min.x as i32, rect.min.y as i32)), Sense::click());
    let fill = if on { Color32::from_rgb(240, 180, 40) } else if resp.hovered() { BTN_HOVER } else { BTN };
    ui.painter().rect_filled(rect, 5.0, fill);
    let col = if on { Color32::BLACK } else if dimmed { DIM } else { TEXT };
    let g = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), col);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, col);
    resp
}

/// Thick horizontal slider with a round handle. Double-click = back to 100 %.
pub fn slider(ui: &mut Ui, rect: Rect, id: u32, v: &mut f32) -> bool {
    let resp = ui.interact(rect, egui::Id::new(("vol_slider", id)), Sense::click_and_drag());
    let pad = 13.0;
    let (x0, x1) = (rect.left() + pad, rect.right() - pad);
    let mut changed = false;
    if resp.is_pointer_button_down_on() || resp.dragged() || resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            let mut nv = ((p.x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            if nv > 0.985 {
                nv = 1.0;
            } else if nv < 0.012 {
                nv = 0.0;
            }
            if (nv - *v).abs() > 1e-4 {
                *v = nv;
                changed = true;
            }
        }
    }
    if resp.double_clicked() {
        *v = 1.0;
        changed = true;
    }
    let cy = rect.center().y;
    let hx = x0 + (x1 - x0) * *v;
    let track = Rect::from_min_max(pos2(x0 - 4.0, cy - 5.0), pos2(x1 + 4.0, cy + 5.0));
    ui.painter().rect_filled(track, 5.0, TRACK);
    ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(hx, track.max.y)), 5.0, ACCENT);
    let active = resp.hovered() || resp.dragged();
    ui.painter().circle_filled(pos2(hx, cy), if active { 12.5 } else { 11.0 }, Color32::from_rgb(235, 238, 245));
    ui.painter().circle_stroke(pos2(hx, cy), if active { 12.5 } else { 11.0 }, Stroke::new(3.0, ACCENT));
    changed
}
