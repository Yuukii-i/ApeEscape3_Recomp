#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod widgets;

use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, UiBuilder, vec2};
use songmixer::arrange::{Arrangement, BarState, PartArrange, Pattern, SongNotes};
use songmixer::mix::{self, ChanMix, Mix, MixFile, Mixes, PartMix, SongEntry, SongGroup, TickRange};
use songmixer::song::{MAX_PARTS, Song, format_note_range};
use songmixer::synth::{PAUSED, PLAYING, STOPPED, Shared};
use songmixer::vfi::{self, Vfi};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};
use widgets::*;

enum Msg {
    Iso(Result<(Arc<Vfi>, Vec<SongEntry>), String>),
    IsoChosen(Option<PathBuf>),
    Song(u64, Result<Arc<Song>, String>),
}

enum IsoState {
    Missing(Option<String>),
    Loading,
    Ready,
}

struct PartRow {
    name: String,
    samples: Vec<u32>,
    lo: u8,
    hi: u8,
    range_text: String,
    volume: f32,
    solo: bool,
    bar_hits: Vec<u32>,
    max_bar_hits: u32,
    has_notes: bool,
    arr: PartArrange,
}

struct Row {
    channel: u8,
    name: String,
    volume: f32,
    solo: bool,
    open: bool,
    parts: Vec<PartRow>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragAction {
    Mute,
    Unmute,
    Fill,
    ClearFill,
}

struct TimelineDrag {
    ch_idx: usize,
    part_idx: Option<usize>,
    action: DragAction,
    undo_pushed: bool,
}

struct PatternMenu {
    ch_idx: usize,
    part_idx: Option<usize>,
    bar: usize,
    pos: egui::Pos2,
}

struct Mixer {
    song: Arc<Song>,
    notes: SongNotes,
    arrangement: Arc<Arrangement>,
    level: String,
    rows: Vec<Row>,
    saved_path: Option<PathBuf>,
    baseline: String,
    sections: bool,
    cell_bars: usize,
    zoom: f32,
    scroll_x: f32,
    undo: Vec<Vec<Vec<PartArrange>>>,
    redo: Vec<Vec<Vec<PartArrange>>>,
    drag: Option<TimelineDrag>,
    pattern_menu: Option<PatternMenu>,
}

impl Mixer {
    fn snapshot(&self) -> String {
        let mut s = self.level.trim().to_string();
        for r in &self.rows {
            s.push_str(&format!("|{}:{}:{:.3}", r.channel, r.name, r.volume));
            for (i, p) in r.parts.iter().enumerate() {
                s.push_str(&format!(",{}:{}:{:.3}:{}:{}", i, p.name, p.volume, p.arr.pattern.first_bar, p.arr.pattern.bar_count));
                s.push(':');
                for b in &p.arr.bars {
                    s.push(match b {
                        BarState::Original => '.',
                        BarState::Muted => 'M',
                        BarState::Filled => 'F',
                    });
                }
            }
        }
        s
    }
    fn dirty(&self) -> bool {
        self.snapshot() != self.baseline
    }
    fn capture_arrange(&self) -> Vec<Vec<PartArrange>> {
        self.rows.iter().map(|r| r.parts.iter().map(|p| p.arr.clone()).collect()).collect()
    }
    fn restore_arrange(&mut self, state: Vec<Vec<PartArrange>>) {
        for (r, pr_list) in self.rows.iter_mut().zip(state) {
            for (p, pa) in r.parts.iter_mut().zip(pr_list) {
                p.arr = pa;
            }
        }
    }
    fn push_undo(&mut self) {
        let snap = self.capture_arrange();
        if self.undo.len() >= 100 {
            self.undo.remove(0);
        }
        self.undo.push(snap);
        self.redo.clear();
    }
    fn rebuild_arrangement(&mut self) -> Arc<Arrangement> {
        let state = self.capture_arrange();
        self.arrangement = Arrangement::build(&self.song, &self.notes, &state);
        self.arrangement.clone()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Pending {
    Back,
    Quit,
}

struct App {
    ctx: egui::Context,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    iso: IsoState,
    vfi: Option<Arc<Vfi>>,
    songs: Vec<SongEntry>,
    saved: HashMap<String, MixFile>,
    search: String,
    shared: Arc<Shared>,
    audio: audio::Audio,
    mixer: Option<Mixer>,
    loading: Option<String>,
    load_seq: u64,
    mix_dir: PathBuf,
    status: Option<(String, bool, Instant)>,
    pending: Option<Pending>,
    allow_close: bool,
    last_audio_try: Instant,
    was_playing: u8,
}

fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("SongMixer").join("disc.txt"))
}

fn load_config() -> Option<PathBuf> {
    let p = std::fs::read_to_string(config_path()?).ok()?;
    let p = PathBuf::from(p.trim());
    p.is_file().then_some(p)
}

fn save_config(p: &Path) {
    if let Some(c) = config_path() {
        if let Some(d) = c.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(c, p.to_string_lossy().as_bytes());
    }
}

fn fmt_time(t: f64) -> String {
    let s = t.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> App {
        setup_style(&cc.egui_ctx);
        let (tx, rx) = channel();
        let root = vfi::find_repo_root()
            .or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())))
            .unwrap_or_else(|| PathBuf::from("."));
        let mix_dir = root.join("mods").join("music_mix");
        let mut app = App {
            ctx: cc.egui_ctx.clone(),
            tx,
            rx,
            iso: IsoState::Missing(None),
            vfi: None,
            songs: vec![],
            saved: HashMap::new(),
            search: String::new(),
            shared: Shared::new(),
            audio: audio::Audio::new(),
            mixer: None,
            loading: None,
            load_seq: 0,
            mix_dir,
            status: None,
            pending: None,
            allow_close: false,
            last_audio_try: Instant::now(),
            was_playing: STOPPED,
        };
        app.refresh_saved();
        let iso = load_config().or_else(|| vfi::find_iso(&[]));
        if let Some(p) = iso {
            app.open_iso(p);
        }
        app
    }

    fn open_iso(&mut self, p: PathBuf) {
        self.iso = IsoState::Loading;
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let r = Vfi::open(&p).map(|v| {
                save_config(&p);
                let songs = mix::list_songs(&v);
                (Arc::new(v), songs)
            });
            let _ = tx.send(Msg::Iso(r));
            ctx.request_repaint();
        });
    }

    fn refresh_saved(&mut self) {
        let mut map = HashMap::new();
        for (_, m) in mix::scan(&self.mix_dir) {
            map.entry(m.song.clone()).or_insert(m);
        }
        self.saved = map;
    }

    fn say(&mut self, text: impl Into<String>, error: bool) {
        self.status = Some((text.into(), error, Instant::now()));
    }

    fn start_load(&mut self, id: &str) {
        let Some(v) = self.vfi.clone() else { return };
        self.load_seq += 1;
        let seq = self.load_seq;
        self.loading = Some(id.to_string());
        let id = id.to_string();
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let r = songmixer::load_song(&v, &id);
            let _ = tx.send(Msg::Song(seq, r));
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Iso(Ok((v, songs))) => {
                    self.vfi = Some(v);
                    self.songs = songs;
                    self.iso = IsoState::Ready;
                }
                Msg::Iso(Err(e)) => self.iso = IsoState::Missing(Some(e)),
                Msg::IsoChosen(Some(p)) => self.open_iso(p),
                Msg::IsoChosen(None) => {}
                Msg::Song(seq, r) => {
                    if seq != self.load_seq {
                        continue;
                    }
                    self.loading = None;
                    match r {
                        Ok(song) => self.open_mixer(song),
                        Err(e) => self.say(e, true),
                    }
                }
            }
        }
        self.audio.drain_returned();
    }

    fn open_mixer(&mut self, song: Arc<Song>) {
        let saved = mix::find_for_song(&self.mix_dir, &song.id);
        let notes = SongNotes::extract(&song);
        let num_bars = song.bars.len();
        let mut rows: Vec<Row> = song
            .channels
            .iter()
            .map(|c| {
                let c0 = (c.channel - 1) as usize;
                Row {
                    channel: c.channel,
                    name: c.default_name.clone(),
                    volume: 1.0,
                    solo: false,
                    open: false,
                    parts: c
                        .parts
                        .iter()
                        .enumerate()
                        .map(|(pi, p)| {
                            let def_pat = notes.ch_notes[c0]
                                .get(pi)
                                .map(|pn| pn.default_pattern)
                                .unwrap_or(Pattern { first_bar: 0, bar_count: 1 });
                            let max_bar_hits = p.bar_hits.iter().copied().max().unwrap_or(1).max(1);
                            PartRow {
                                name: p.default_name.clone(),
                                samples: p.samples.clone(),
                                lo: p.lo,
                                hi: p.hi,
                                range_text: format_note_range(p.lo, p.hi),
                                volume: 1.0,
                                solo: false,
                                bar_hits: p.bar_hits.clone(),
                                max_bar_hits,
                                has_notes: p.hits > 0,
                                arr: PartArrange::new(num_bars, def_pat),
                            }
                        })
                        .collect(),
                }
            })
            .collect();
        let mut level = mix::known_level(&song.id).unwrap_or("").to_string();
        let mut saved_path = None;
        if let Some((p, f)) = saved {
            level = f.level.clone();
            for cm in &f.mixes.crouch.channels {
                if let Some(r) = rows.iter_mut().find(|r| r.channel == cm.channel) {
                    if cm.volume.is_finite() {
                        r.volume = cm.volume.clamp(0.0, 1.0) as f32;
                    }
                    if !cm.name.trim().is_empty() {
                        r.name = cm.name.clone();
                    }
                    for pm in &cm.parts {
                        if let Some(part) = r.parts.iter_mut().find(|p| p.samples == pm.samples) {
                            if pm.volume.is_finite() {
                                part.volume = pm.volume.clamp(0.0, 1.0) as f32;
                            }
                            if !pm.name.trim().is_empty() {
                                part.name = pm.name.clone();
                            }
                            for tr in &pm.mute {
                                for b in 0..num_bars {
                                    if song.bars[b].tick_end > tr.start_tick && song.bars[b].tick_start < tr.end_tick {
                                        part.arr.bars[b] = BarState::Muted;
                                    }
                                }
                            }
                            for tr in &pm.fill {
                                for b in 0..num_bars {
                                    if song.bars[b].tick_end > tr.start_tick && song.bars[b].tick_start < tr.end_tick {
                                        if part.bar_hits.get(b).copied().unwrap_or(0) == 0 && part.has_notes {
                                            part.arr.bars[b] = BarState::Filled;
                                        }
                                    }
                                }
                            }
                            if let Some(pat_tr) = &pm.pattern {
                                let mut first_b = None;
                                let mut last_b = 0usize;
                                for b in 0..num_bars {
                                    if song.bars[b].tick_end > pat_tr.start_tick && song.bars[b].tick_start < pat_tr.end_tick {
                                        if first_b.is_none() {
                                            first_b = Some(b);
                                        }
                                        last_b = b;
                                    }
                                }
                                if let Some(fb) = first_b {
                                    let cnt = last_b - fb + 1;
                                    let bar_count = if cnt >= 4 { 4 } else if cnt >= 2 { 2 } else { 1 };
                                    part.arr.pattern = Pattern { first_bar: fb, bar_count };
                                }
                            }
                        }
                    }
                }
            }
            saved_path = Some(p);
        }
        for r in &mut rows {
            r.open = r.parts.len() >= 2 && (r.parts.iter().any(|p| p.volume < 1.0) || r.parts.iter().any(|p| p.arr.has_timeline_edits()));
        }
        self.shared.transport.store(STOPPED, Relaxed);
        self.shared.solo.store(0, Relaxed);
        self.shared.clear_part_solos();
        self.shared.crouch.store(true, Relaxed);
        for c in 0..16 {
            self.shared.set_vol(c, 1.0);
            for p in 0..MAX_PARTS {
                self.shared.set_part_vol(c, p, 1.0);
            }
        }
        self.shared.len.store(song.loop_end.to_bits(), Relaxed);
        self.shared.pos.store(0f64.to_bits(), Relaxed);
        let init_state: Vec<Vec<PartArrange>> = rows.iter().map(|r| r.parts.iter().map(|p| p.arr.clone()).collect()).collect();
        let arrangement = Arrangement::build(&song, &notes, &init_state);
        self.audio.ensure(&self.shared);
        self.audio.send_song(song.clone());
        self.audio.send_arrangement(arrangement.clone());
        let mut m = Mixer {
            song,
            notes,
            arrangement,
            level,
            rows,
            saved_path,
            baseline: String::new(),
            sections: false,
            cell_bars: 4,
            zoom: 1.0,
            scroll_x: 0.0,
            undo: Vec::new(),
            redo: Vec::new(),
            drag: None,
            pattern_menu: None,
        };
        m.baseline = m.snapshot();
        if m.song.miss_count > 0 {
            let n = m.song.miss_count;
            self.say(format!("{n} notes of this song have no sound in the bank and will be silent."), false);
        }
        self.mixer = Some(m);
    }

    fn go_back(&mut self) {
        self.shared.transport.store(STOPPED, Relaxed);
        self.mixer = None;
        self.refresh_saved();
    }

    fn save(&mut self) -> bool {
        let Some(m) = &mut self.mixer else { return false };
        let bars_grid = &m.song.bars;
        let num_bars = bars_grid.len();
        let bars_to_ranges = |states: &[BarState], target: BarState| -> Vec<TickRange> {
            let mut out = Vec::new();
            let mut start: Option<usize> = None;
            for (b, &st) in states.iter().enumerate() {
                if st == target {
                    if start.is_none() {
                        start = Some(b);
                    }
                } else if let Some(s) = start.take() {
                    out.push(TickRange { start_tick: bars_grid[s].tick_start, end_tick: bars_grid[b - 1].tick_end });
                }
            }
            if let Some(s) = start {
                if !bars_grid.is_empty() {
                    out.push(TickRange { start_tick: bars_grid[s].tick_start, end_tick: bars_grid[bars_grid.len() - 1].tick_end });
                }
            }
            out
        };
        let file = MixFile {
            version: 3,
            song: m.song.id.clone(),
            level: m.level.trim().to_string(),
            mixes: Mixes {
                crouch: Mix {
                    fade_ms: 400,
                    channels: m
                        .rows
                        .iter()
                        .map(|r| {
                            let write_parts = r.parts.len() >= 2 || r.parts.iter().any(|p| p.arr.has_timeline_edits());
                            ChanMix {
                                channel: r.channel,
                                name: r.name.trim().to_string(),
                                volume: r.volume as f64,
                                parts: if write_parts {
                                    r.parts
                                        .iter()
                                        .map(|p| {
                                            let mute = bars_to_ranges(&p.arr.bars, BarState::Muted);
                                            let fill = bars_to_ranges(&p.arr.bars, BarState::Filled);
                                            let pattern = if fill.is_empty() || num_bars == 0 {
                                                None
                                            } else {
                                                let first = p.arr.pattern.first_bar.min(num_bars - 1);
                                                let last = (first + (p.arr.pattern.bar_count as usize).max(1) - 1).min(num_bars - 1);
                                                Some(TickRange { start_tick: bars_grid[first].tick_start, end_tick: bars_grid[last].tick_end })
                                            };
                                            PartMix {
                                                samples: p.samples.clone(),
                                                low: p.lo,
                                                high: p.hi,
                                                name: p.name.trim().to_string(),
                                                volume: p.volume as f64,
                                                mute,
                                                fill,
                                                pattern,
                                            }
                                        })
                                        .collect()
                                } else {
                                    Vec::new()
                                },
                            }
                        })
                        .collect(),
                },
            },
        };
        match mix::save(&self.mix_dir, &file, m.saved_path.as_deref()) {
            Ok(p) => {
                m.saved_path = Some(p.clone());
                m.baseline = m.snapshot();
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.say(format!("Saved mods/music_mix/{name}"), false);
                self.refresh_saved();
                true
            }
            Err(e) => {
                self.say(e, true);
                false
            }
        }
    }

    fn transport_toggle(&self) {
        let t = self.shared.transport.load(Relaxed);
        self.shared.transport.store(if t == PLAYING { PAUSED } else { PLAYING }, Relaxed);
    }

    // ---------- screens ----------

    fn ui_list(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("list_top").frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(16, 12))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Song Mixer").size(22.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let w = ui.available_width().min(320.0);
                    ui.add_sized(
                        [w, 28.0],
                        egui::TextEdit::singleline(&mut self.search).hint_text("Search songs or levels"),
                    );
                });
            });
        });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(16, 8))).show(ui, |ui| {
            match &self.iso {
                IsoState::Loading => {
                    ui.add_space(30.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Loading...");
                    });
                    return;
                }
                IsoState::Missing(err) => {
                    ui.add_space(30.0);
                    ui.label(RichText::new("The game disc image was not found.").size(18.0));
                    if let Some(e) = err {
                        ui.colored_label(ERR, e.as_str());
                    }
                    ui.label("Choose your Ape Escape 3 disc image (.iso). It is only read, never copied.");
                    ui.add_space(8.0);
                    if ui.add(egui::Button::new("Choose disc image...").min_size(vec2(200.0, 34.0))).clicked() {
                        let tx = self.tx.clone();
                        let ctx = self.ctx.clone();
                        std::thread::spawn(move || {
                            let p = rfd::FileDialog::new().set_title("Choose the Ape Escape 3 disc image").add_filter("Disc image", &["iso", "bin"]).pick_file();
                            let _ = tx.send(Msg::IsoChosen(p));
                            ctx.request_repaint();
                        });
                    }
                    return;
                }
                IsoState::Ready => {}
            }
            if self.loading.is_some() {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("Loading {}...", self.loading.as_deref().unwrap_or("")));
                });
                ui.add_space(4.0);
            }
            let q = self.search.trim().to_ascii_lowercase();
            struct SongListItem {
                id: String,
                name: Option<String>,
                group: SongGroup,
                has_saved_file: bool,
            }
            let mut grouped: [Vec<SongListItem>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for s in &self.songs {
                let saved_file = self.saved.get(&s.id);
                let (name, group) = mix::classify_song(&s.id, saved_file);
                if !q.is_empty() {
                    let id_match = s.id.to_ascii_lowercase().contains(&q);
                    let saved_match = saved_file.is_some_and(|f| f.level.to_ascii_lowercase().contains(&q));
                    let known_match = mix::known_level(&s.id).is_some_and(|l| l.to_ascii_lowercase().contains(&q));
                    if !id_match && !saved_match && !known_match {
                        continue;
                    }
                }
                let idx = match group {
                    SongGroup::ToMix => 0,
                    SongGroup::Mixed => 1,
                    SongGroup::Unnamed => 2,
                };
                grouped[idx].push(SongListItem {
                    id: s.id.clone(),
                    name,
                    group,
                    has_saved_file: saved_file.is_some(),
                });
            }
            for bucket in &mut grouped {
                bucket.sort_by(|a, b| mix::cmp_song_items(a.name.as_deref(), &a.id, b.name.as_deref(), &b.id));
            }
            enum ListRow {
                Heading(&'static str, usize),
                Song {
                    id: String,
                    name: Option<String>,
                    group: SongGroup,
                    has_saved_file: bool,
                    row_idx: usize,
                },
            }
            let mut rows_out: Vec<ListRow> = Vec::new();
            for (group, bucket) in [
                (SongGroup::ToMix, &grouped[0]),
                (SongGroup::Mixed, &grouped[1]),
                (SongGroup::Unnamed, &grouped[2]),
            ] {
                if bucket.is_empty() {
                    continue;
                }
                rows_out.push(ListRow::Heading(group.title(), bucket.len()));
                for (row_idx, item) in bucket.iter().enumerate() {
                    rows_out.push(ListRow::Song {
                        id: item.id.clone(),
                        name: item.name.clone(),
                        group: item.group,
                        has_saved_file: item.has_saved_file,
                        row_idx,
                    });
                }
            }
            if rows_out.is_empty() {
                ui.label(RichText::new("No song matches the search.").color(DIM));
            }
            let row_h = 34.0;
            let mut open: Option<String> = None;
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row_h, rows_out.len(), |ui, range| {
                for i in range {
                    match &rows_out[i] {
                        ListRow::Heading(title, count) => {
                            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h - 2.0), Sense::hover());
                            let text = format!("{title} ({count})");
                            let g = ui.painter().layout_no_wrap(text, egui::FontId::proportional(13.0), DIM);
                            ui.painter().galley(egui::pos2(rect.left() + 8.0, rect.bottom() - g.size().y - 4.0), g, DIM);
                        }
                        ListRow::Song { id, name, group, has_saved_file, row_idx } => {
                            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), row_h - 2.0), Sense::click());
                            let fill = if resp.hovered() { HOVER } else if row_idx % 2 == 0 { ROW_A } else { ROW_B };
                            ui.painter().rect_filled(rect, 4.0, fill);
                            let mid = rect.center().y;
                            let mut x = rect.left() + 12.0;
                            if let Some(level) = name {
                                let g = ui.painter().layout_no_wrap(level.clone(), egui::FontId::proportional(16.0), TEXT);
                                let w = g.size().x;
                                ui.painter().galley(egui::pos2(x, mid - g.size().y / 2.0), g, TEXT);
                                x += w + 14.0;
                            }
                            let g = ui.painter().layout_no_wrap(id.clone(), egui::FontId::proportional(14.0), DIM);
                            ui.painter().galley(egui::pos2(x, mid - g.size().y / 2.0), g, DIM);
                            if *group == SongGroup::Mixed {
                                let g = ui.painter().layout_no_wrap("mix saved".into(), egui::FontId::proportional(13.0), ACCENT);
                                let w = g.size().x;
                                ui.painter().circle_filled(egui::pos2(rect.right() - w - 22.0, mid), 4.0, ACCENT);
                                ui.painter().galley(egui::pos2(rect.right() - w - 12.0, mid - g.size().y / 2.0), g, ACCENT);
                            } else if *has_saved_file {
                                let g = ui.painter().layout_no_wrap("name saved".into(), egui::FontId::proportional(13.0), DIM);
                                let w = g.size().x;
                                ui.painter().circle_filled(egui::pos2(rect.right() - w - 22.0, mid), 4.0, DIM);
                                ui.painter().galley(egui::pos2(rect.right() - w - 12.0, mid - g.size().y / 2.0), g, DIM);
                            }
                            if resp.clicked() && self.loading.is_none() {
                                open = Some(id.clone());
                            }
                        }
                    }
                }
            });
            if let Some(id) = open {
                self.start_load(&id);
            }
        });
    }

    fn ui_mixer(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let shared = self.shared.clone();
        let Some(mut m) = self.mixer.take() else { return };
        let mut want_back = false;
        let mut want_save = false;
        let t = shared.transport.load(Relaxed);

        egui::Panel::top("mixer_top").frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(14, 10))).show(ui, |ui| {
            let full = ui.available_rect_before_wrap();
            let bw = 46.0;
            let gap = 8.0;
            let cw = bw * 3.0 + gap * 2.0;
            let cx = full.center().x;
            let h = 40.0;
            let left = egui::Rect::from_min_max(full.min, egui::pos2(cx - cw / 2.0 - 12.0, full.min.y + h));
            let center = egui::Rect::from_min_size(egui::pos2(cx - cw / 2.0, full.min.y), vec2(cw, h));
            let right = egui::Rect::from_min_max(egui::pos2(cx + cw / 2.0 + 12.0, full.min.y), egui::pos2(full.max.x, full.min.y + h));
            ui.allocate_rect(egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.min.y + h)), Sense::hover());

            ui.scope_builder(UiBuilder::new().max_rect(left).layout(Layout::left_to_right(Align::Center)), |ui| {
                if icon_button(ui, Icon::Back, vec2(36.0, 34.0), false).on_hover_text("Back to the song list").clicked() {
                    want_back = true;
                }
                let w = ui.available_width().max(60.0);
                ui.add_sized([w, 32.0], egui::TextEdit::singleline(&mut m.level).hint_text("Level name").font(egui::FontId::proportional(18.0)));
            });
            ui.scope_builder(UiBuilder::new().max_rect(center).layout(Layout::left_to_right(Align::Center)), |ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if icon_button(ui, Icon::Play, vec2(bw, 38.0), t == PLAYING).on_hover_text("Play").clicked() {
                    shared.transport.store(PLAYING, Relaxed);
                }
                if icon_button(ui, Icon::Pause, vec2(bw, 38.0), t == PAUSED).on_hover_text("Pause").clicked() {
                    if t == PLAYING {
                        shared.transport.store(PAUSED, Relaxed);
                    }
                }
                if icon_button(ui, Icon::Stop, vec2(bw, 38.0), false).on_hover_text("Stop (back to the start)").clicked() {
                    shared.transport.store(STOPPED, Relaxed);
                }
            });
            ui.scope_builder(UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center)), |ui| {
                if text_button(ui, "Save", vec2(70.0, 34.0), m.dirty() || m.saved_path.is_none(), true).on_hover_text("Save this mix").clicked() {
                    want_save = true;
                }
                let mut crouch = shared.crouch.load(Relaxed);
                if segmented(ui, &mut crouch, vec2(150.0, 34.0)).on_hover_text("Normal = the original song. Crouch = the mix you are setting; switching fades over 0.4 s like in the game.").changed() {
                    shared.crouch.store(crouch, Relaxed);
                }
            });
            ui.add_space(6.0);
            // position line
            let pos = shared.position();
            let len = shared.length().max(0.001);
            let has_expandable = m.rows.iter().any(|r| r.parts.len() >= 2);
            let any_open = m.rows.iter().any(|r| r.parts.len() >= 2 && r.open);
            let toggle_label = if any_open { "Close all" } else { "Open all" };
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} / {}", fmt_time(pos), fmt_time(len))).monospace().color(DIM));
                let note = if m.song.loop_markers { "loops" } else { "loops from the start" };
                let w = ui.available_width();
                let info = format!("{}  ·  {note}", m.song.id);
                let galley_w = (info.len() as f32) * 7.0 + 10.0;
                let btn_w = if has_expandable { 94.0 } else { 0.0 };
                let bar_w = (w - galley_w - btn_w).max(80.0);
                let (rect, resp) = ui.allocate_exact_size(vec2(bar_w, 18.0), Sense::click_and_drag());
                let track = egui::Rect::from_center_size(rect.center(), vec2(rect.width(), 6.0));
                ui.painter().rect_filled(track, 3.0, TRACK);
                let frac = (pos / len).clamp(0.0, 1.0) as f32;
                ui.painter().rect_filled(egui::Rect::from_min_size(track.min, vec2(track.width() * frac, 6.0)), 3.0, ACCENT);
                if resp.clicked() || resp.dragged() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let f = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0) as f64;
                        shared.request_seek(f * len);
                    }
                }
                ui.label(RichText::new(info).color(DIM));
                if has_expandable {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(egui::Button::new(RichText::new(toggle_label).size(13.5)).min_size(vec2(84.0, 22.0))).clicked() {
                            let want = !any_open;
                            for r in &mut m.rows {
                                if r.parts.len() >= 2 {
                                    r.open = want;
                                }
                            }
                        }
                    });
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let sec_btn = egui::Button::new(RichText::new("Sections").size(13.5).color(if m.sections { Color32::WHITE } else { TEXT }))
                    .fill(if m.sections { ACCENT } else { BTN })
                    .min_size(vec2(76.0, 24.0));
                if ui.add(sec_btn).clicked() {
                    m.sections = !m.sections;
                }
                if m.sections {
                    ui.separator();
                    ui.label(RichText::new("Cell:").size(13.0).color(DIM));
                    for sz in [1usize, 2, 4, 8] {
                        let sel = m.cell_bars == sz;
                        let b = egui::Button::new(RichText::new(format!("{sz}")).size(13.0).color(if sel { Color32::WHITE } else { TEXT }))
                            .fill(if sel { ACCENT } else { BTN })
                            .min_size(vec2(26.0, 22.0));
                        if ui.add(b).clicked() {
                            m.cell_bars = sz;
                        }
                    }
                    ui.separator();
                    ui.label(RichText::new("Zoom:").size(13.0).color(DIM));
                    if ui.add(egui::Button::new(RichText::new("-").size(13.0)).min_size(vec2(24.0, 22.0))).clicked() {
                        m.zoom = (m.zoom / 1.25).max(1.0);
                    }
                    ui.label(RichText::new(format!("{:.1}x", m.zoom)).size(13.0).monospace().color(DIM));
                    if ui.add(egui::Button::new(RichText::new("+").size(13.0)).min_size(vec2(24.0, 22.0))).clicked() {
                        m.zoom = (m.zoom * 1.25).min(16.0);
                    }
                }
            });
        });

        // status line
        egui::Panel::bottom("mixer_bottom").frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(14, 6))).show(ui, |ui| {
            ui.horizontal(|ui| {
                let mut shown = false;
                if let Some((txt, err, when)) = &self.status {
                    if *err || when.elapsed() < Duration::from_secs(6) {
                        ui.colored_label(if *err { ERR } else { ACCENT }, txt.as_str());
                        shown = true;
                    }
                }
                if !shown {
                    let tip = if m.sections {
                        "Click a blue section to mute it. Click a dark section to keep the instrument playing there."
                    } else if shared.crouch.load(Relaxed) {
                        "Crouch: drag the bars to set how loud each instrument is while crouching. Double-click a bar to reset it."
                    } else {
                        "Normal: this is the original song. Switch to Crouch to hear your mix."
                    };
                    ui.label(RichText::new(tip).color(DIM));
                }
                if !self.audio.ok() {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.colored_label(ERR, "No sound output - trying to reconnect...");
                    });
                }
            });
        });

        let mut timeline_changed = false;
        let mut want_push_undo = false;

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(14, 8))).show(ui, |ui| {
            let any_solo = m.rows.iter().any(|r| r.solo || r.parts.iter().any(|p| p.solo));
            let left_margin = 140.0f32;
            let pos_sec = shared.position();
            let total_len = m.song.bars.last().map(|b| b.time_end).unwrap_or(m.song.length()).max(0.001);

            if m.sections {
                let avail_w = ui.available_width();
                let view_w = (avail_w - left_margin).max(100.0);
                let mut total_w = view_w * m.zoom;
                m.scroll_x = m.scroll_x.clamp(0.0, (total_w - view_w).max(0.0));

                // Ctrl+wheel zoom & horizontal scroll over timeline area
                let panel_rect = ui.available_rect_before_wrap();
                let lane_x_min = panel_rect.left() + left_margin;
                let hover_pos = ui.input(|i| i.pointer.hover_pos());
                if let Some(hp) = hover_pos {
                    if hp.x >= lane_x_min && panel_rect.contains(hp) {
                        let (zoom_delta, shift, sdelta) = ui.input(|i| (i.zoom_delta(), i.modifiers.shift, i.smooth_scroll_delta));
                        if (zoom_delta - 1.0).abs() > 1e-4 {
                            let old_zoom = m.zoom;
                            let new_zoom = (old_zoom * zoom_delta).clamp(1.0, 16.0);
                            if (new_zoom - old_zoom).abs() > 1e-4 {
                                let rel_x = (hp.x - lane_x_min + m.scroll_x) / (view_w * old_zoom);
                                m.zoom = new_zoom;
                                total_w = view_w * m.zoom;
                                m.scroll_x = (rel_x * total_w - (hp.x - lane_x_min)).clamp(0.0, (total_w - view_w).max(0.0));
                            }
                            ui.ctx().input_mut(|i| i.smooth_scroll_delta.y = 0.0);
                        } else if sdelta.x.abs() > 0.0 || (shift && sdelta.y.abs() > 0.0) {
                            let dx = if sdelta.x.abs() > 0.0 { -sdelta.x } else { -sdelta.y };
                            m.scroll_x = (m.scroll_x + dx).clamp(0.0, (total_w - view_w).max(0.0));
                        }
                    }
                }

                // Ruler
                let (ruler_row, _) = ui.allocate_exact_size(vec2(avail_w, 24.0), Sense::hover());
                let ruler_rect = egui::Rect::from_min_max(egui::pos2(ruler_row.left() + left_margin, ruler_row.top()), ruler_row.max);
                let r_resp = ui.interact(ruler_rect, ui.scope_id().with("timeline_ruler"), Sense::click_and_drag());
                let rp = ui.painter().with_clip_rect(ruler_rect);
                rp.rect_filled(ruler_rect, 3.0, PANEL);
                let avg_bar_px = total_w / m.song.bars.len().max(1) as f32;
                let label_step = if avg_bar_px >= 26.0 { 1 } else if avg_bar_px >= 13.0 { 2 } else if avg_bar_px >= 6.5 { 4 } else if avg_bar_px >= 3.2 { 8 } else { 16 };
                for (bi, b) in m.song.bars.iter().enumerate() {
                    let x = ruler_rect.left() - m.scroll_x + (b.time_start / total_len) as f32 * total_w;
                    if x >= ruler_rect.left() - 2.0 && x <= ruler_rect.right() + 2.0 {
                        let major = bi % label_step == 0;
                        let tick_top = if major { ruler_rect.top() + 2.0 } else { ruler_rect.bottom() - 6.0 };
                        rp.line_segment([egui::pos2(x, tick_top), egui::pos2(x, ruler_rect.bottom())], egui::Stroke::new(1.0, if major { DIM } else { TRACK }));
                        if major {
                            let g = rp.layout_no_wrap(format!("{}", bi + 1), egui::FontId::proportional(11.0), DIM);
                            rp.galley(egui::pos2(x + 3.0, ruler_rect.top() + 2.0), g, DIM);
                        }
                    }
                }
                if m.song.loop_markers {
                    for lt in [m.song.loop_start, m.song.loop_end] {
                        let lx = ruler_rect.left() - m.scroll_x + (lt / total_len) as f32 * total_w;
                        if lx >= ruler_rect.left() - 4.0 && lx <= ruler_rect.right() + 4.0 {
                            rp.line_segment([egui::pos2(lx, ruler_rect.top()), egui::pos2(lx, ruler_rect.bottom())], egui::Stroke::new(2.0, LOOP_MARK));
                        }
                    }
                }
                let px = ruler_rect.left() - m.scroll_x + (pos_sec / total_len) as f32 * total_w;
                if px >= ruler_rect.left() && px <= ruler_rect.right() {
                    rp.line_segment([egui::pos2(px, ruler_rect.top()), egui::pos2(px, ruler_rect.bottom())], egui::Stroke::new(2.0, Color32::WHITE));
                }
                if r_resp.clicked() || r_resp.dragged() {
                    if let Some(p) = r_resp.interact_pointer_pos() {
                        let f = ((p.x - ruler_rect.left() + m.scroll_x) / total_w).clamp(0.0, 1.0) as f64;
                        shared.request_seek((f * total_len).min(m.song.loop_end));
                    }
                }

                if m.zoom > 1.0 {
                    let (sb_row, _) = ui.allocate_exact_size(vec2(avail_w, 8.0), Sense::hover());
                    let sb_rect = egui::Rect::from_min_max(egui::pos2(sb_row.left() + left_margin, sb_row.top() + 1.0), egui::pos2(sb_row.right(), sb_row.bottom() - 1.0));
                    let sb_resp = ui.interact(sb_rect, ui.scope_id().with("timeline_hscroll"), Sense::click_and_drag());
                    ui.painter().rect_filled(sb_rect, 3.0, PANEL);
                    let thumb_w = (view_w / total_w * sb_rect.width()).max(24.0);
                    let max_scroll = (total_w - view_w).max(1.0);
                    let thumb_x = sb_rect.left() + (m.scroll_x / max_scroll) * (sb_rect.width() - thumb_w);
                    let thumb = egui::Rect::from_min_size(egui::pos2(thumb_x, sb_rect.top()), vec2(thumb_w, sb_rect.height()));
                    ui.painter().rect_filled(thumb, 3.0, if sb_resp.hovered() || sb_resp.dragged() { ACCENT } else { BTN_HOVER });
                    if sb_resp.dragged() {
                        let dx = sb_resp.drag_delta().x;
                        let track_span = (sb_rect.width() - thumb_w).max(1.0);
                        m.scroll_x = (m.scroll_x + dx / track_span * max_scroll).clamp(0.0, max_scroll);
                    } else if sb_resp.clicked() {
                        if let Some(p) = sb_resp.interact_pointer_pos() {
                            let f = ((p.x - sb_rect.left() - thumb_w * 0.5) / (sb_rect.width() - thumb_w).max(1.0)).clamp(0.0, 1.0);
                            m.scroll_x = f * max_scroll;
                        }
                    }
                }
                ui.add_space(2.0);
            }

            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let row_h = 44.0;
                let part_h = 34.0;
                let num_channels = m.rows.len();
                for i in 0..num_channels {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
                    ui.painter().rect_filled(rect, 4.0, if i % 2 == 0 { ROW_A } else { ROW_B });
                    let c0 = (m.rows[i].channel - 1) as usize;
                    let cy = rect.center().y;
                    let num_parts = m.rows[i].parts.len();
                    // expand/collapse arrow for 2+ parts
                    if num_parts >= 2 {
                        let arrow_rect = egui::Rect::from_center_size(egui::pos2(rect.left() + 14.0, cy), vec2(20.0, 28.0));
                        let aresp = ui.interact(arrow_rect, ui.scope_id().with(("arrow", m.rows[i].channel)), Sense::click());
                        let col = if aresp.hovered() { TEXT } else { DIM };
                        let ac = arrow_rect.center();
                        let pts = if m.rows[i].open {
                            vec![egui::pos2(ac.x - 4.5, ac.y - 3.0), egui::pos2(ac.x + 4.5, ac.y - 3.0), egui::pos2(ac.x, ac.y + 4.0)]
                        } else {
                            vec![egui::pos2(ac.x - 3.0, ac.y - 4.5), egui::pos2(ac.x + 4.0, ac.y), egui::pos2(ac.x - 3.0, ac.y + 4.5)]
                        };
                        ui.painter().add(egui::Shape::convex_polygon(pts, col, egui::Stroke::NONE));
                        if aresp.clicked() {
                            m.rows[i].open = !m.rows[i].open;
                        }
                    }
                    // activity light
                    let lvl = (shared.activity(c0) * 3.0).clamp(0.0, 1.0);
                    let light = if lvl > 0.02 && t == PLAYING { lerp_color(DARK_LIGHT, LIGHT_ON, lvl) } else { DARK_LIGHT };
                    ui.painter().circle_filled(egui::pos2(rect.left() + 34.0, cy), 6.0, light);
                    // name
                    let name_w = (rect.width() * 0.25).clamp(120.0, 260.0);
                    let name_rect = egui::Rect::from_min_size(egui::pos2(rect.left() + 48.0, cy - 15.0), vec2(name_w, 30.0));
                    ui.put(name_rect, egui::TextEdit::singleline(&mut m.rows[i].name).hint_text("Name"));
                    // split mark on closed row when any part volume != 1.0
                    let split = !m.rows[i].open && num_parts >= 2 && m.rows[i].parts.iter().any(|p| (p.volume - 1.0).abs() > 1e-4);
                    let mut slider_left = name_rect.right() + 14.0;
                    if split {
                        let badge = egui::Rect::from_min_size(egui::pos2(slider_left, cy - 9.0), vec2(38.0, 18.0));
                        ui.painter().rect_filled(badge, 4.0, BTN_HOVER);
                        let g = ui.painter().layout_no_wrap("split".to_string(), egui::FontId::proportional(12.0), LIGHT_ON);
                        ui.painter().galley(badge.center() - g.size() / 2.0, g, LIGHT_ON);
                        slider_left += 46.0;
                    }
                    // right controls
                    let solo_rect = egui::Rect::from_center_size(egui::pos2(rect.right() - 36.0, cy), vec2(56.0, 28.0));
                    let pct_rect = egui::Rect::from_center_size(egui::pos2(rect.right() - 36.0 - 28.0 - 10.0 - 32.0, cy), vec2(64.0, 28.0));
                    let slider_rect = egui::Rect::from_min_max(egui::pos2(slider_left, cy - 14.0), egui::pos2(pct_rect.left() - 12.0, cy + 14.0));
                    if slider_rect.width() > 40.0 {
                        slider(ui, slider_rect, m.rows[i].channel as u32, &mut m.rows[i].volume);
                    }
                    let mut pct = (m.rows[i].volume * 100.0).round();
                    if ui.put(pct_rect, egui::DragValue::new(&mut pct).range(0.0..=100.0).speed(0.5).suffix(" %").fixed_decimals(0)).changed() {
                        m.rows[i].volume = (pct / 100.0).clamp(0.0, 1.0);
                    }
                    let dim_others = any_solo && !m.rows[i].solo;
                    if toggle_button(ui, solo_rect, "Solo", m.rows[i].solo, dim_others).on_hover_text("Listen to this instrument alone. Not saved.").clicked() {
                        m.rows[i].solo = !m.rows[i].solo;
                    }

                    // channel timeline lane
                    if m.sections {
                        let (lane_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
                        ui.painter().rect_filled(lane_row, 3.0, if i % 2 == 0 { ROW_A } else { ROW_B });
                        let btns_rect = egui::Rect::from_min_size(lane_row.min, vec2(left_margin - 4.0, lane_row.height()));
                        let can_fill = m.rows[i].parts.iter().any(|p| p.has_notes);
                        ui.scope_builder(UiBuilder::new().max_rect(btns_rect).layout(Layout::left_to_right(Align::Center)), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if ui.add_enabled(can_fill, egui::Button::new(RichText::new("Fill all gaps").size(11.5)).min_size(vec2(78.0, 20.0))).clicked() {
                                want_push_undo = true;
                                for p in &mut m.rows[i].parts {
                                    if p.has_notes {
                                        for (b, st) in p.arr.bars.iter_mut().enumerate() {
                                            if p.bar_hits[b] == 0 && *st == BarState::Original {
                                                *st = BarState::Filled;
                                            }
                                        }
                                    }
                                }
                                timeline_changed = true;
                            }
                            if ui.add(egui::Button::new(RichText::new("Reset").size(11.5)).min_size(vec2(48.0, 20.0))).clicked() {
                                want_push_undo = true;
                                for p in &mut m.rows[i].parts {
                                    p.arr.reset();
                                }
                                timeline_changed = true;
                            }
                        });
                        let lane_rect = egui::Rect::from_min_max(egui::pos2(lane_row.left() + left_margin, lane_row.top() + 2.0), egui::pos2(lane_row.right(), lane_row.bottom() - 2.0));
                        draw_lane(
                            ui,
                            &m.song,
                            &mut m.rows,
                            i,
                            None,
                            lane_rect,
                            m.cell_bars,
                            m.zoom,
                            m.scroll_x,
                            pos_sec,
                            total_len,
                            &mut m.drag,
                            &mut want_push_undo,
                            &mut m.pattern_menu,
                            &mut timeline_changed,
                        );
                    }

                    // indented part rows
                    if m.rows[i].open && num_parts >= 2 {
                        for pi in 0..num_parts {
                            let (full_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), part_h), Sense::hover());
                            let prect = egui::Rect::from_min_max(egui::pos2(full_rect.left() + 26.0, full_rect.top()), full_rect.max);
                            ui.painter().rect_filled(prect, 4.0, PANEL);
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(egui::pos2(prect.left(), prect.top() + 3.0), vec2(2.5, prect.height() - 6.0)),
                                1.0,
                                TRACK,
                            );
                            let pcy = prect.center().y;
                            let plvl = (shared.part_activity(c0, pi) * 3.0).clamp(0.0, 1.0);
                            let plight = if plvl > 0.02 && t == PLAYING { lerp_color(DARK_LIGHT, LIGHT_ON, plvl) } else { DARK_LIGHT };
                            ui.painter().circle_filled(egui::pos2(prect.left() + 14.0, pcy), 4.5, plight);

                            let p_name_w = (prect.width() * 0.22).clamp(100.0, 200.0);
                            let p_name_rect = egui::Rect::from_min_size(egui::pos2(prect.left() + 26.0, pcy - 12.0), vec2(p_name_w, 24.0));
                            ui.put(p_name_rect, egui::TextEdit::singleline(&mut m.rows[i].parts[pi].name).hint_text("Part"));

                            let range_x = p_name_rect.right() + 8.0;
                            let range_w = 78.0;
                            let rg = ui.painter().layout_no_wrap(m.rows[i].parts[pi].range_text.clone(), egui::FontId::proportional(12.5), DIM);
                            ui.painter().galley(egui::pos2(range_x, pcy - rg.size().y / 2.0), rg, DIM);

                            let p_solo_rect = egui::Rect::from_center_size(egui::pos2(prect.right() - 36.0, pcy), vec2(56.0, 24.0));
                            let p_pct_rect = egui::Rect::from_center_size(egui::pos2(prect.right() - 36.0 - 28.0 - 10.0 - 32.0, pcy), vec2(64.0, 24.0));
                            let p_slider_rect = egui::Rect::from_min_max(
                                egui::pos2(range_x + range_w + 8.0, pcy - 12.0),
                                egui::pos2(p_pct_rect.left() - 12.0, pcy + 12.0),
                            );
                            if p_slider_rect.width() > 40.0 {
                                let sid = ((m.rows[i].channel as u32) << 16) | (pi as u32 + 1);
                                slider(ui, p_slider_rect, sid, &mut m.rows[i].parts[pi].volume);
                            }
                            let mut ppct = (m.rows[i].parts[pi].volume * 100.0).round();
                            if ui.put(p_pct_rect, egui::DragValue::new(&mut ppct).range(0.0..=100.0).speed(0.5).suffix(" %").fixed_decimals(0)).changed() {
                                m.rows[i].parts[pi].volume = (ppct / 100.0).clamp(0.0, 1.0);
                            }
                            let p_dim = any_solo && !m.rows[i].parts[pi].solo;
                            if toggle_button(ui, p_solo_rect, "Solo", m.rows[i].parts[pi].solo, p_dim).on_hover_text("Listen to this part alone. Not saved.").clicked() {
                                m.rows[i].parts[pi].solo = !m.rows[i].parts[pi].solo;
                            }

                            if m.sections {
                                let (plane_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
                                let p_bg = egui::Rect::from_min_max(egui::pos2(plane_row.left() + 26.0, plane_row.top()), plane_row.max);
                                ui.painter().rect_filled(p_bg, 3.0, PANEL);
                                let btns_rect = egui::Rect::from_min_max(egui::pos2(plane_row.left() + 26.0, plane_row.top()), egui::pos2(plane_row.left() + left_margin - 4.0, plane_row.bottom()));
                                let can_fill = m.rows[i].parts[pi].has_notes;
                                ui.scope_builder(UiBuilder::new().max_rect(btns_rect).layout(Layout::left_to_right(Align::Center)), |ui| {
                                    ui.spacing_mut().item_spacing.x = 3.0;
                                    if ui.add_enabled(can_fill, egui::Button::new(RichText::new("Fill all gaps").size(10.5)).min_size(vec2(62.0, 18.0))).clicked() {
                                        want_push_undo = true;
                                        let p = &mut m.rows[i].parts[pi];
                                        for (b, st) in p.arr.bars.iter_mut().enumerate() {
                                            if p.bar_hits[b] == 0 && *st == BarState::Original {
                                                *st = BarState::Filled;
                                            }
                                        }
                                        timeline_changed = true;
                                    }
                                    if ui.add(egui::Button::new(RichText::new("Reset").size(10.5)).min_size(vec2(42.0, 18.0))).clicked() {
                                        want_push_undo = true;
                                        m.rows[i].parts[pi].arr.reset();
                                        timeline_changed = true;
                                    }
                                });
                                let plane_rect = egui::Rect::from_min_max(egui::pos2(plane_row.left() + left_margin, plane_row.top() + 2.0), egui::pos2(plane_row.right(), plane_row.bottom() - 2.0));
                                draw_lane(
                                    ui,
                                    &m.song,
                                    &mut m.rows,
                                    i,
                                    Some(pi),
                                    plane_rect,
                                    m.cell_bars,
                                    m.zoom,
                                    m.scroll_x,
                                    pos_sec,
                                    total_len,
                                    &mut m.drag,
                                    &mut want_push_undo,
                                    &mut m.pattern_menu,
                                    &mut timeline_changed,
                                );
                            }
                        }
                    }
                    ui.add_space(2.0);
                }
            });
        });

        // right-click pattern menu
        if let Some(menu) = m.pattern_menu.as_ref().map(|x| (x.ch_idx, x.part_idx, x.bar, x.pos)) {
            let (ch_idx, part_idx, bar, pos) = menu;
            let mut close = false;
            let area_resp = egui::Area::new(egui::Id::new("pattern_ctx_menu"))
                .fixed_pos(pos)
                .order(egui::Order::Foreground)
                .show(&ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.label(RichText::new("Use as pattern:").size(13.0).color(DIM));
                        for len in [1u8, 2, 4] {
                            let label = if len == 1 { "1 bar".to_string() } else { format!("{len} bars") };
                            if ui.button(label).clicked() {
                                want_push_undo = true;
                                let max_bars = m.song.bars.len();
                                let first_bar = bar.min(max_bars.saturating_sub(len as usize));
                                match part_idx {
                                    Some(pi) => m.rows[ch_idx].parts[pi].arr.pattern = Pattern { first_bar, bar_count: len },
                                    None => {
                                        for p in &mut m.rows[ch_idx].parts {
                                            p.arr.pattern = Pattern { first_bar, bar_count: len };
                                        }
                                    }
                                }
                                timeline_changed = true;
                                close = true;
                            }
                        }
                    });
                });
            if close || ctx.input(|i| i.key_pressed(egui::Key::Escape) || (i.pointer.any_pressed() && !area_resp.response.rect.contains(i.pointer.interact_pos().unwrap_or_default()))) {
                m.pattern_menu = None;
            }
        }

        if ctx.input(|i| !i.pointer.primary_down()) {
            m.drag = None;
        }

        if want_push_undo {
            m.push_undo();
        }

        // push values to the audio thread
        let mut mask = 0u32;
        let mut part_mask = [[0u64; 4]; 16];
        for c in 0..16 {
            shared.set_vol(c, 1.0);
        }
        for r in &m.rows {
            let c0 = (r.channel - 1) as usize;
            shared.set_vol(c0, r.volume);
            if r.solo {
                mask |= 1 << c0;
            }
            for (pi, p) in r.parts.iter().enumerate() {
                shared.set_part_vol(c0, pi, p.volume);
                if p.solo && pi < MAX_PARTS {
                    part_mask[c0][pi / 64] |= 1u64 << (pi % 64);
                }
            }
        }
        for c in 0..16 {
            for w in 0..4 {
                shared.part_solo[c][w].store(part_mask[c][w], Relaxed);
            }
        }
        shared.solo.store(mask, Relaxed);

        // keyboard
        if !ctx.egui_wants_keyboard_input() {
            let (space, undo_k, redo_k) = ctx.input(|i| {
                let ctrl = i.modifiers.ctrl || i.modifiers.command;
                let space = i.key_pressed(egui::Key::Space);
                let undo = ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::Z);
                let redo = (ctrl && i.key_pressed(egui::Key::Y)) || (ctrl && i.modifiers.shift && i.key_pressed(egui::Key::Z));
                (space, undo, redo)
            });
            if space {
                self.transport_toggle();
            }
            if undo_k {
                if let Some(prev) = m.undo.pop() {
                    m.redo.push(m.capture_arrange());
                    m.restore_arrange(prev);
                    timeline_changed = true;
                }
            } else if redo_k {
                if let Some(next) = m.redo.pop() {
                    m.undo.push(m.capture_arrange());
                    m.restore_arrange(next);
                    timeline_changed = true;
                }
            }
        }
        if timeline_changed {
            let arr = m.rebuild_arrangement();
            self.audio.send_arrangement(arr);
        }
        let dirty = m.dirty();
        self.mixer = Some(m);
        if want_save {
            self.save();
        }
        if want_back {
            if dirty {
                self.pending = Some(Pending::Back);
            } else {
                self.go_back();
            }
        }
    }

    fn ui_pending(&mut self, ctx: &egui::Context) {
        let Some(p) = self.pending else { return };
        let mut choice: Option<u8> = None; // 0 save, 1 discard, 2 stay
        egui::Modal::new(egui::Id::new("unsaved")).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.label(RichText::new("Unsaved changes").size(18.0).strong());
            ui.add_space(6.0);
            ui.label("This mix has changes that are not saved yet.");
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(if p == Pending::Quit { "Save and quit" } else { "Save and leave" }).fill(ACCENT)).clicked() {
                    choice = Some(0);
                }
                if ui.button(if p == Pending::Quit { "Quit without saving" } else { "Leave without saving" }).clicked() {
                    choice = Some(1);
                }
                if ui.button("Stay").clicked() {
                    choice = Some(2);
                }
            });
        });
        match choice {
            Some(0) => {
                if self.save() {
                    self.finish_pending(p);
                } else {
                    self.pending = None;
                }
            }
            Some(1) => self.finish_pending(p),
            Some(_) => self.pending = None,
            None => {}
        }
    }

    fn finish_pending(&mut self, p: Pending) {
        self.pending = None;
        match p {
            Pending::Back => self.go_back(),
            Pending::Quit => {
                self.allow_close = true;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll();

        // window close with unsaved work
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.mixer.as_ref().is_some_and(|m| m.dirty()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending = Some(Pending::Quit);
            }
        }

        // audio device watch (reconnect)
        if self.mixer.is_some() {
            if self.shared.device_lost.load(Relaxed) || !self.audio.ok() {
                if self.last_audio_try.elapsed() > Duration::from_millis(1000) {
                    self.last_audio_try = Instant::now();
                    let pos = self.shared.position();
                    self.audio.reset();
                    self.shared.device_lost.store(false, Relaxed);
                    self.audio.ensure(&self.shared);
                    if self.audio.ok() {
                        if let Some(m) = &self.mixer {
                            self.audio.send_song(m.song.clone());
                            self.audio.send_arrangement(m.arrangement.clone());
                            self.shared.request_seek(pos);
                        }
                        self.say("Sound output reconnected.", false);
                    }
                }
            }
            let t = self.shared.transport.load(Relaxed);
            if t == PLAYING {
                ctx.request_repaint_after(Duration::from_millis(33));
            } else if self.was_playing == PLAYING {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
            self.was_playing = t;
        }
        if self.loading.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        if self.mixer.is_some() {
            self.ui_mixer(ui);
        } else {
            self.ui_list(ui);
        }
        self.ui_pending(&ctx);
    }

    fn on_exit(&mut self) {
        self.shared.transport.store(STOPPED, Relaxed);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("Song Mixer hit a problem and has to close.\n\n{info}");
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("Song Mixer").set_description(msg).show();
    }));
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Song Mixer")
            .with_inner_size([960.0, 640.0])
            .with_min_inner_size([700.0, 450.0]),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native("Song Mixer", opts, Box::new(|cc| Ok(Box::new(App::new(cc))))) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Song Mixer")
            .set_description(format!("The window could not be opened:\n{e}"))
            .show();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_lane(
    ui: &mut egui::Ui,
    song: &Song,
    rows: &mut [Row],
    ch_idx: usize,
    part_idx: Option<usize>,
    lane_rect: egui::Rect,
    cell_bars: usize,
    zoom: f32,
    scroll_x: f32,
    pos_sec: f64,
    total_len: f64,
    drag: &mut Option<TimelineDrag>,
    want_push_undo: &mut bool,
    pattern_menu: &mut Option<PatternMenu>,
    timeline_changed: &mut bool,
) {
    let resp = ui.interact(lane_rect, ui.scope_id().with(("lane", ch_idx, part_idx)), Sense::click_and_drag());
    let total_w = lane_rect.width() * zoom;
    let num_bars = song.bars.len();
    let p = ui.painter().with_clip_rect(lane_rect);
    p.rect_filled(lane_rect, 2.0, Color32::from_rgb(20, 20, 22));

    for c_start in (0..num_bars).step_by(cell_bars) {
        let c_end = (c_start + cell_bars).min(num_bars);
        for b in c_start..c_end {
            let bar = &song.bars[b];
            let bx0 = lane_rect.left() - scroll_x + (bar.time_start / total_len) as f32 * total_w;
            let bx1 = lane_rect.left() - scroll_x + (bar.time_end / total_len) as f32 * total_w;
            if bx1 < lane_rect.left() || bx0 > lane_rect.right() {
                continue;
            }
            let inset = if bx1 - bx0 > 4.0 { 0.5 } else { 0.0 };
            let brect = egui::Rect::from_min_max(
                egui::pos2(bx0 + inset, lane_rect.top() + 1.0),
                egui::pos2((bx1 - inset).max(bx0 + 1.0), lane_rect.bottom() - 1.0),
            );
            let in_pat = match part_idx {
                Some(pi) => {
                    let part = &rows[ch_idx].parts[pi];
                    let hits = part.bar_hits[b];
                    match part.arr.bars[b] {
                        BarState::Muted => {
                            p.rect_stroke(brect, 1.5, egui::Stroke::new(1.5, CELL_MUTE_STROKE), egui::StrokeKind::Inside);
                        }
                        BarState::Filled => {
                            p.rect_filled(brect, 1.5, CELL_FILL);
                        }
                        BarState::Original if hits > 0 => {
                            let t = (hits as f32 / part.max_bar_hits as f32).sqrt().clamp(0.0, 1.0);
                            p.rect_filled(brect, 1.5, lerp_color(CELL_PLAY_LO, CELL_PLAY_HI, t));
                        }
                        BarState::Original => {
                            p.rect_filled(brect, 1.5, CELL_SILENT);
                        }
                    }
                    b >= part.arr.pattern.first_bar && b < part.arr.pattern.first_bar + part.arr.pattern.bar_count as usize
                }
                None => {
                    let parts = &rows[ch_idx].parts;
                    let any_filled = parts.iter().any(|pr| pr.arr.bars[b] == BarState::Filled);
                    let mut max_play: Option<f32> = None;
                    for pr in parts {
                        if pr.arr.bars[b] == BarState::Original && pr.bar_hits[b] > 0 {
                            let t = (pr.bar_hits[b] as f32 / pr.max_bar_hits as f32).sqrt().clamp(0.0, 1.0);
                            max_play = Some(max_play.map_or(t, |m| m.max(t)));
                        }
                    }
                    let any_muted = parts.iter().any(|pr| pr.arr.bars[b] == BarState::Muted);
                    if any_filled {
                        p.rect_filled(brect, 1.5, CELL_FILL);
                    } else if let Some(t) = max_play {
                        p.rect_filled(brect, 1.5, lerp_color(CELL_PLAY_LO, CELL_PLAY_HI, t));
                    } else if any_muted {
                        p.rect_stroke(brect, 1.5, egui::Stroke::new(1.5, CELL_MUTE_STROKE), egui::StrokeKind::Inside);
                    } else {
                        p.rect_filled(brect, 1.5, CELL_SILENT);
                    }
                    parts.iter().any(|pr| b >= pr.arr.pattern.first_bar && b < pr.arr.pattern.first_bar + pr.arr.pattern.bar_count as usize)
                }
            };
            if in_pat {
                p.circle_filled(egui::pos2(brect.center().x, brect.bottom() - 3.5), 2.0, Color32::WHITE);
            }
        }
        if c_start > 0 {
            let cx = lane_rect.left() - scroll_x + (song.bars[c_start].time_start / total_len) as f32 * total_w;
            if cx >= lane_rect.left() && cx <= lane_rect.right() {
                p.line_segment(
                    [egui::pos2(cx, lane_rect.top()), egui::pos2(cx, lane_rect.bottom())],
                    egui::Stroke::new(1.0, Color32::from_rgb(55, 55, 62)),
                );
            }
        }
    }

    let px = lane_rect.left() - scroll_x + (pos_sec / total_len) as f32 * total_w;
    if px >= lane_rect.left() && px <= lane_rect.right() {
        p.line_segment(
            [egui::pos2(px, lane_rect.top()), egui::pos2(px, lane_rect.bottom())],
            egui::Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 180)),
        );
    }

    if num_bars == 0 {
        return;
    }
    let bar_at_x = |x: f32| -> usize {
        let t = (((x - lane_rect.left() + scroll_x) / total_w) as f64 * total_len).clamp(0.0, total_len);
        song.bar_at_time(t)
    };

    if ui.input(|i| i.pointer.primary_pressed()) && resp.hovered() && drag.is_none() {
        if let Some(ppos) = ui.input(|i| i.pointer.interact_pos()) {
            let b = bar_at_x(ppos.x);
            let c_start = (b / cell_bars) * cell_bars;
            let c_end = (c_start + cell_bars).min(num_bars);
            let part_range = match part_idx {
                Some(pi) => pi..pi + 1,
                None => 0..rows[ch_idx].parts.len(),
            };
            let mut has_play = false;
            let mut has_muted = false;
            let mut has_silent = false;
            let mut has_filled = false;
            for pi in part_range {
                let pr = &rows[ch_idx].parts[pi];
                for bb in c_start..c_end {
                    match pr.arr.bars[bb] {
                        BarState::Original if pr.bar_hits[bb] > 0 => has_play = true,
                        BarState::Muted => has_muted = true,
                        BarState::Original if pr.has_notes => has_silent = true,
                        BarState::Original => {}
                        BarState::Filled => has_filled = true,
                    }
                }
            }
            let action = if has_play {
                Some(DragAction::Mute)
            } else if has_muted {
                Some(DragAction::Unmute)
            } else if has_silent {
                Some(DragAction::Fill)
            } else if has_filled {
                Some(DragAction::ClearFill)
            } else {
                None
            };
            if let Some(action) = action {
                *drag = Some(TimelineDrag { ch_idx, part_idx, action, undo_pushed: false });
            }
        }
    }

    if let Some(d) = drag.as_mut() {
        if d.ch_idx == ch_idx && d.part_idx == part_idx && ui.input(|i| i.pointer.primary_down()) {
            if let Some(ppos) = ui.input(|i| i.pointer.interact_pos()) {
                if ppos.x >= lane_rect.left() && ppos.x <= lane_rect.right() {
                    let b = bar_at_x(ppos.x);
                    let c_start = (b / cell_bars) * cell_bars;
                    let c_end = (c_start + cell_bars).min(num_bars);
                    let part_range = match part_idx {
                        Some(pi) => pi..pi + 1,
                        None => 0..rows[ch_idx].parts.len(),
                    };
                    let mut changed = false;
                    for pi in part_range {
                        let pr = &mut rows[ch_idx].parts[pi];
                        for bb in c_start..c_end {
                            let hits = pr.bar_hits[bb];
                            let new_st = match (d.action, pr.arr.bars[bb]) {
                                (DragAction::Mute, BarState::Original) if hits > 0 => Some(BarState::Muted),
                                (DragAction::Unmute, BarState::Muted) => Some(BarState::Original),
                                (DragAction::Fill, BarState::Original) if hits == 0 && pr.has_notes => Some(BarState::Filled),
                                (DragAction::ClearFill, BarState::Filled) => Some(BarState::Original),
                                _ => None,
                            };
                            if let Some(ns) = new_st {
                                pr.arr.bars[bb] = ns;
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        if !d.undo_pushed {
                            *want_push_undo = true;
                            d.undo_pushed = true;
                        }
                        *timeline_changed = true;
                    }
                }
            }
        }
    }

    if resp.secondary_clicked() {
        if let Some(ppos) = resp.interact_pointer_pos() {
            let b = bar_at_x(ppos.x);
            let is_playing = match part_idx {
                Some(pi) => {
                    let pr = &rows[ch_idx].parts[pi];
                    pr.arr.bars[b] == BarState::Original && pr.bar_hits[b] > 0
                }
                None => rows[ch_idx]
                    .parts
                    .iter()
                    .any(|pr| pr.arr.bars[b] == BarState::Original && pr.bar_hits[b] > 0),
            };
            if is_playing {
                *pattern_menu = Some(PatternMenu { ch_idx, part_idx, bar: b, pos: ppos });
            }
        }
    }
}

#[allow(dead_code)]
fn _unused(_: Color32) {}
