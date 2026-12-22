//! Real-time sequencer + sampler. `Engine::render` does no allocation, locking or I/O.

use crate::arrange::{Arrangement, FillEvent};
use crate::midi::Kind;
use crate::song::{MAX_PARTS, Song};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering::Relaxed};

pub const MAX_VOICES: usize = 96;
pub const STOPPED: u8 = 0;
pub const PLAYING: u8 = 1;
pub const PAUSED: u8 = 2;
const NO_SEEK: u64 = u64::MAX;

/// Everything the window and the audio callback share. All plain atomics.
pub struct Shared {
    /// volume per channel (f32 bits), 0..1
    pub vol: [AtomicU32; 16],
    /// volume per (channel, part) (f32 bits), 0..1
    pub part_vol: [[AtomicU32; MAX_PARTS]; 16],
    /// bit n = channel n+1 is soloed
    pub solo: AtomicU32,
    /// bit p of part_solo[c][p / 64] = part p of channel c+1 is soloed
    pub part_solo: [[AtomicU64; 4]; 16],
    /// true = crouch mix, false = original song
    pub crouch: AtomicBool,
    pub transport: AtomicU8,
    /// position and length in seconds (f64 bits)
    pub pos: AtomicU64,
    pub len: AtomicU64,
    pub seek: AtomicU64,
    /// activity level per channel (f32 bits)
    pub activity: [AtomicU32; 16],
    /// activity level per (channel, part) (f32 bits)
    pub part_activity: [[AtomicU32; MAX_PARTS]; 16],
    pub voices: AtomicU32,
    pub device_lost: AtomicBool,
}

impl Shared {
    pub fn new() -> Arc<Shared> {
        Arc::new(Shared {
            vol: std::array::from_fn(|_| AtomicU32::new(1.0f32.to_bits())),
            part_vol: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(1.0f32.to_bits()))),
            solo: AtomicU32::new(0),
            part_solo: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU64::new(0))),
            crouch: AtomicBool::new(true),
            transport: AtomicU8::new(STOPPED),
            pos: AtomicU64::new(0f64.to_bits()),
            len: AtomicU64::new(0f64.to_bits()),
            seek: AtomicU64::new(NO_SEEK),
            activity: std::array::from_fn(|_| AtomicU32::new(0)),
            part_activity: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(0))),
            voices: AtomicU32::new(0),
            device_lost: AtomicBool::new(false),
        })
    }
    pub fn set_vol(&self, ch0: usize, v: f32) {
        self.vol[ch0].store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
    }
    pub fn get_vol(&self, ch0: usize) -> f32 {
        f32::from_bits(self.vol[ch0].load(Relaxed))
    }
    pub fn set_part_vol(&self, ch0: usize, part: usize, v: f32) {
        if ch0 < 16 && part < MAX_PARTS {
            self.part_vol[ch0][part].store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
        }
    }
    pub fn get_part_vol(&self, ch0: usize, part: usize) -> f32 {
        if ch0 < 16 && part < MAX_PARTS {
            f32::from_bits(self.part_vol[ch0][part].load(Relaxed))
        } else {
            1.0
        }
    }
    pub fn set_part_solo(&self, ch0: usize, part: usize, on: bool) {
        if ch0 < 16 && part < MAX_PARTS {
            let word = &self.part_solo[ch0][part / 64];
            let bit = 1u64 << (part % 64);
            if on {
                word.fetch_or(bit, Relaxed);
            } else {
                word.fetch_and(!bit, Relaxed);
            }
        }
    }
    pub fn get_part_solo(&self, ch0: usize, part: usize) -> bool {
        if ch0 < 16 && part < MAX_PARTS {
            (self.part_solo[ch0][part / 64].load(Relaxed) >> (part % 64)) & 1 != 0
        } else {
            false
        }
    }
    pub fn clear_part_solos(&self) {
        for ch in &self.part_solo {
            for w in ch {
                w.store(0, Relaxed);
            }
        }
    }
    pub fn activity(&self, ch0: usize) -> f32 {
        f32::from_bits(self.activity[ch0].load(Relaxed))
    }
    pub fn part_activity(&self, ch0: usize, part: usize) -> f32 {
        if ch0 < 16 && part < MAX_PARTS {
            f32::from_bits(self.part_activity[ch0][part].load(Relaxed))
        } else {
            0.0
        }
    }
    pub fn position(&self) -> f64 {
        f64::from_bits(self.pos.load(Relaxed))
    }
    pub fn length(&self) -> f64 {
        f64::from_bits(self.len.load(Relaxed))
    }
    pub fn request_seek(&self, t: f64) {
        self.seek.store(t.max(0.0).to_bits(), Relaxed);
    }
}

#[derive(Clone, Copy)]
struct Chan {
    prog: u8,
    cc7: u8,
    cc11: u8,
    pan: u8,
    bend: i16,
    sustain: bool,
}
impl Chan {
    const DEFAULT: Chan = Chan { prog: 0, cc7: 100, cc11: 127, pan: 64, bend: 0, sustain: false };
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VoiceKind {
    Original,
    OriginalMuted,
    Fill,
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    kind: VoiceKind,
    mute_ramp: f32,
    ch: u8,
    part: u8,
    note: u8,
    released: bool,
    held: bool,
    sample: u32,
    pos: f64,
    /// 2^((note - root + fine/16)/12), at the 44.1 kHz native rate
    ratio: f64,
    bend_range: f32,
    amp: f32,
    pan_off: i32,
    adsr1: u16,
    adsr2: u16,
    env: i32,
    phase: Phase,
    counter: u32,
    adsr_acc: f64,
}
impl Voice {
    const OFF: Voice = Voice {
        active: false,
        kind: VoiceKind::Original,
        mute_ramp: 1.0,
        ch: 0,
        part: 0,
        note: 0,
        released: false,
        held: false,
        sample: 0,
        pos: 0.0,
        ratio: 1.0,
        bend_range: 2.0,
        amp: 0.0,
        pan_off: 0,
        adsr1: 0,
        adsr2: 0,
        env: 0,
        phase: Phase::Attack,
        counter: 0,
        adsr_acc: 0.0,
    };
}

fn step_rate(env: &mut i32, counter: &mut u32, rate: u32, exp: bool, dec: bool) {
    if rate >= 127 {
        return;
    }
    let shift = rate >> 2;
    let base = 7 - (rate & 3) as i32;
    let mut threshold = if shift > 11 { 1u32 << (shift - 11) } else { 1 };
    if !dec && exp && *env > 0x6000 {
        threshold <<= 2;
    }
    *counter += 1;
    if *counter < threshold {
        return;
    }
    *counter = 0;
    let mut step = if shift < 11 { base << (11 - shift) } else { base };
    if dec {
        if exp {
            step = (step * *env) >> 15;
            if step == 0 && *env > 0 {
                step = 1;
            }
        }
        *env = (*env - step).max(0);
    } else {
        *env = (*env + step).min(0x7FFF);
    }
}

impl Voice {
    fn step_adsr(&mut self) {
        match self.phase {
            Phase::Attack => {
                let ar = ((self.adsr1 >> 8) & 0x7F) as u32;
                let exp = self.adsr1 & 0x8000 != 0;
                step_rate(&mut self.env, &mut self.counter, ar, exp, false);
                if self.env >= 0x7FFF {
                    self.env = 0x7FFF;
                    self.phase = Phase::Decay;
                    self.counter = 0;
                }
            }
            Phase::Decay => {
                let dr = (((self.adsr1 >> 4) & 0x0F) as u32) << 2;
                let sl = ((((self.adsr1 & 0x0F) as i32) + 1) << 11).min(0x7FFF);
                step_rate(&mut self.env, &mut self.counter, dr, true, true);
                if self.env <= sl {
                    self.phase = Phase::Sustain;
                    self.counter = 0;
                }
            }
            Phase::Sustain => {
                let sr = ((self.adsr2 >> 6) & 0x7F) as u32;
                let exp = self.adsr2 & 0x8000 != 0;
                let dec = self.adsr2 & 0x4000 != 0;
                step_rate(&mut self.env, &mut self.counter, sr, exp, dec);
                if self.env <= 0 {
                    self.active = false;
                }
            }
            Phase::Release => {
                let rr = ((self.adsr2 & 0x1F) as u32) << 2;
                let exp = self.adsr2 & 0x20 != 0;
                step_rate(&mut self.env, &mut self.counter, rr, exp, true);
                if self.env <= 0 {
                    self.env = 0;
                    self.active = false;
                }
            }
        }
    }
    fn release(&mut self) {
        if self.active && !self.released {
            self.released = true;
            self.phase = Phase::Release;
            self.counter = 0;
        }
    }
}

pub struct Engine {
    song: Option<Arc<Song>>,
    arrangement: Option<Arc<Arrangement>>,
    ev_idx: usize,
    fill_idx: usize,
    cur_bar: usize,
    pos: f64,
    chans: [Chan; 16],
    voices: [Voice; MAX_VOICES],
    part_crouch: [[f32; MAX_PARTS]; 16],
    part_crouch_g0: [[f32; MAX_PARTS]; 16],
    part_solo_mult: [[f32; MAX_PARTS]; 16],
    part_solo_g0: [[f32; MAX_PARTS]; 16],
    gain_init: bool,
    fade: f32,
    run: f32,
    reset_done: bool,
    lim: f32,
    act: [f32; 16],
    part_act: [[f32; MAX_PARTS]; 16],
    part_peaks: [[f32; MAX_PARTS]; 16],
    /// tests turn the limiter off to check that channels add up exactly
    pub limiter: bool,
}

impl Engine {
    pub fn new() -> Engine {
        Engine {
            song: None,
            arrangement: None,
            ev_idx: 0,
            fill_idx: 0,
            cur_bar: 0,
            pos: 0.0,
            chans: [Chan::DEFAULT; 16],
            voices: [Voice::OFF; MAX_VOICES],
            part_crouch: [[1.0; MAX_PARTS]; 16],
            part_crouch_g0: [[1.0; MAX_PARTS]; 16],
            part_solo_mult: [[1.0; MAX_PARTS]; 16],
            part_solo_g0: [[1.0; MAX_PARTS]; 16],
            gain_init: false,
            fade: 1.0,
            run: 0.0,
            reset_done: true,
            lim: 1.0,
            act: [0.0; 16],
            part_act: [[0.0; MAX_PARTS]; 16],
            part_peaks: [[0.0; MAX_PARTS]; 16],
            limiter: true,
        }
    }

    /// Swaps the song. Returns the old one so the caller can free it off the audio thread.
    pub fn load(&mut self, song: Option<Arc<Song>>) -> Option<Arc<Song>> {
        let old = std::mem::replace(&mut self.song, song);
        self.reset_all();
        self.run = 0.0;
        self.gain_init = false;
        self.act = [0.0; 16];
        self.part_act = [[0.0; MAX_PARTS]; 16];
        old
    }

    /// Swaps the arrangement. Returns the old one so the caller can free it off the audio thread.
    pub fn set_arrangement(&mut self, arr: Option<Arc<Arrangement>>) -> Option<Arc<Arrangement>> {
        let old = std::mem::replace(&mut self.arrangement, arr);
        for v in self.voices.iter_mut() {
            if v.active && v.kind == VoiceKind::Fill {
                v.held = false;
                v.release();
            }
        }
        if let Some(a) = &self.arrangement {
            self.fill_idx = a.fill_events.partition_point(|e| e.t < self.pos);
            for v in self.voices.iter_mut() {
                if v.active && v.kind == VoiceKind::Original && a.is_muted(v.ch as usize, v.part as usize, self.cur_bar) {
                    v.kind = VoiceKind::OriginalMuted;
                }
            }
        } else {
            self.fill_idx = 0;
            for v in self.voices.iter_mut() {
                if v.active && v.kind == VoiceKind::OriginalMuted && v.mute_ramp > 0.99 {
                    v.kind = VoiceKind::Original;
                }
            }
        }
        old
    }

    fn reset_all(&mut self) {
        for v in self.voices.iter_mut() {
            v.active = false;
        }
        self.chans = [Chan::DEFAULT; 16];
        self.pos = 0.0;
        self.ev_idx = 0;
        self.fill_idx = 0;
        self.cur_bar = 0;
        self.reset_done = true;
    }

    fn seek(&mut self, t: f64) {
        let Some(song) = self.song.clone() else { return };
        let t = t.clamp(0.0, song.loop_end);
        for v in self.voices.iter_mut() {
            v.active = false;
        }
        self.chans = [Chan::DEFAULT; 16];
        let mut i = 0;
        while i < song.midi.events.len() && song.midi.events[i].t < t {
            let e = song.midi.events[i];
            match e.kind {
                Kind::NoteOn { .. } | Kind::NoteOff { .. } => {}
                k => self.apply_state(e.ch as usize, k),
            }
            i += 1;
        }
        self.ev_idx = i;
        self.pos = t;
        self.cur_bar = song.bar_at_time(t);
        self.fill_idx = self.arrangement.as_ref().map_or(0, |a| a.fill_events.partition_point(|e| e.t < t));
    }

    fn apply_state(&mut self, ch: usize, k: Kind) {
        match k {
            Kind::Program(p) => self.chans[ch].prog = p,
            Kind::Bend(b) => self.chans[ch].bend = b,
            Kind::Cc { cc, val } => match cc {
                7 => self.chans[ch].cc7 = val,
                10 => self.chans[ch].pan = val,
                11 => self.chans[ch].cc11 = val,
                64 => {
                    let on = val >= 64;
                    self.chans[ch].sustain = on;
                    if !on {
                        for v in self.voices.iter_mut() {
                            if v.active && v.kind != VoiceKind::Fill && v.ch as usize == ch && v.held {
                                v.held = false;
                                v.release();
                            }
                        }
                    }
                }
                120 | 123 => {
                    for v in self.voices.iter_mut() {
                        if v.active && v.kind != VoiceKind::Fill && v.ch as usize == ch {
                            v.release();
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn alloc_voice(&self, crouch_mode: bool) -> usize {
        if let Some(i) = self.voices.iter().position(|v| !v.active) {
            return i;
        }
        let mut best = 0;
        let mut best_silent = false;
        let mut best_score = f32::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            let silent = if crouch_mode {
                v.kind == VoiceKind::OriginalMuted && v.mute_ramp <= 0.001
            } else {
                v.kind == VoiceKind::Fill
            };
            let s = v.env as f32 / 32768.0 * v.amp * if v.released { 0.5 } else { 1.0 };
            if (silent && !best_silent) || (silent == best_silent && s < best_score) {
                best = i;
                best_silent = silent;
                best_score = s;
            }
        }
        best
    }

    fn note_on(&mut self, ch: usize, note: u8, vel: u8, tick: u64, crouch_mode: bool) {
        let Some(song) = self.song.clone() else { return };
        let prog_no = self.chans[ch].prog;
        let Some(Some(prog)) = song.programs.get(prog_no as usize) else { return };
        let mut found: [Option<(usize, &crate::song::RtTone)>; 8] = [None; 8];
        let mut n = 0;
        if prog.drum {
            if note >= prog.first {
                let t_idx = (note - prog.first) as usize;
                if let Some(Some(t)) = prog.tones.get(t_idx) {
                    found[0] = Some((t_idx, t));
                    n = 1;
                }
            }
        } else {
            for (t_idx, t) in prog.tones.iter().enumerate() {
                if let Some(t) = t {
                    if t.lo <= note && note <= t.hi && n < 8 {
                        found[n] = Some((t_idx, t));
                        n += 1;
                    }
                }
            }
        }
        let bar = song.bar_of_note(tick);
        for &(t_idx, t) in found.iter().take(n).flatten() {
            let part = song.part_for(ch, prog_no, t_idx).unwrap_or(0);
            let muted = self.arrangement.as_ref().is_some_and(|a| a.is_muted(ch, part as usize, bar));
            let slot = self.alloc_voice(crouch_mode);
            let semis = note as f64 - t.root as f64 + t.fine as f64 / 16.0;
            self.voices[slot] = Voice {
                active: true,
                kind: if muted { VoiceKind::OriginalMuted } else { VoiceKind::Original },
                mute_ramp: if muted { 0.0 } else { 1.0 },
                ch: ch as u8,
                part,
                note,
                released: false,
                held: false,
                sample: t.sample,
                pos: 0.0,
                ratio: (semis / 12.0).exp2(),
                bend_range: if t.bend_range == 0 { 2.0 } else { t.bend_range as f32 },
                amp: vel as f32 / 127.0 * prog.vol as f32 / 127.0 * t.vol as f32 / 127.0,
                pan_off: (prog.pan as i32 - 64) + (t.pan as i32 - 64),
                adsr1: t.adsr1,
                adsr2: t.adsr2,
                env: 0,
                phase: Phase::Attack,
                counter: 0,
                adsr_acc: 0.0,
            };
        }
    }

    fn fill_note_on(&mut self, fe: FillEvent, crouch_mode: bool) {
        let Some(song) = self.song.clone() else { return };
        let ch = fe.ch as usize;
        let Some(Some(prog)) = song.programs.get(fe.prog as usize) else { return };
        let mut found: [Option<&crate::song::RtTone>; 8] = [None; 8];
        let mut n = 0;
        if prog.drum {
            if fe.note >= prog.first {
                let t_idx = (fe.note - prog.first) as usize;
                if let Some(Some(t)) = prog.tones.get(t_idx) {
                    if song.part_for(ch, fe.prog, t_idx) == Some(fe.part) {
                        found[0] = Some(t);
                        n = 1;
                    }
                }
            }
        } else {
            for (t_idx, t) in prog.tones.iter().enumerate() {
                if let Some(t) = t {
                    if t.lo <= fe.note && fe.note <= t.hi && n < 8 {
                        if song.part_for(ch, fe.prog, t_idx) == Some(fe.part) {
                            found[n] = Some(t);
                            n += 1;
                        }
                    }
                }
            }
        }
        for &t in found.iter().take(n).flatten() {
            let slot = self.alloc_voice(crouch_mode);
            let semis = fe.note as f64 - t.root as f64 + t.fine as f64 / 16.0;
            self.voices[slot] = Voice {
                active: true,
                kind: VoiceKind::Fill,
                mute_ramp: 1.0,
                ch: fe.ch,
                part: fe.part,
                note: fe.note,
                released: false,
                held: false,
                sample: t.sample,
                pos: 0.0,
                ratio: (semis / 12.0).exp2(),
                bend_range: if t.bend_range == 0 { 2.0 } else { t.bend_range as f32 },
                amp: fe.vel as f32 / 127.0 * prog.vol as f32 / 127.0 * t.vol as f32 / 127.0,
                pan_off: (prog.pan as i32 - 64) + (t.pan as i32 - 64),
                adsr1: t.adsr1,
                adsr2: t.adsr2,
                env: 0,
                phase: Phase::Attack,
                counter: 0,
                adsr_acc: 0.0,
            };
        }
    }

    fn fill_note_off(&mut self, fe: FillEvent) {
        for v in self.voices.iter_mut() {
            if v.active && !v.released && !v.held && v.kind == VoiceKind::Fill && v.ch == fe.ch && v.part == fe.part && v.note == fe.note {
                v.release();
            }
        }
    }

    fn note_off(&mut self, ch: usize, note: u8) {
        let sustain = self.chans[ch].sustain;
        for v in self.voices.iter_mut() {
            if v.active && !v.released && !v.held && v.kind != VoiceKind::Fill && v.ch as usize == ch && v.note == note {
                if sustain {
                    v.held = true;
                } else {
                    v.release();
                }
            }
        }
    }

    fn dispatch(&mut self, ch: usize, k: Kind, tick: u64, crouch_mode: bool) {
        match k {
            Kind::NoteOn { note, vel } => self.note_on(ch, note, vel, tick, crouch_mode),
            Kind::NoteOff { note } => self.note_off(ch, note),
            k => self.apply_state(ch, k),
        }
    }

    pub fn voice_count(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// Fills `out` (interleaved stereo) with `rate` Hz audio.
    pub fn render(&mut self, sh: &Shared, rate: f32, out: &mut [f32]) {
        let total = out.len() / 2;
        let rate_f = rate.max(8000.0);
        let want = sh.transport.load(Relaxed);
        let sk = sh.seek.swap(NO_SEEK, Relaxed);
        if sk != NO_SEEK {
            self.seek(f64::from_bits(sk));
        }
        let song = match &self.song {
            Some(s) => s.clone(),
            None => {
                out.fill(0.0);
                sh.voices.store(0, Relaxed);
                return;
            }
        };
        let (loop_start, loop_end) = (song.loop_start, song.loop_end.max(song.loop_start + 0.001));
        sh.len.store(song.loop_end.to_bits(), Relaxed);
        let mut peaks = [0f32; 16];
        for ci in &song.channels {
            let c = (ci.channel - 1) as usize;
            for p in 0..ci.parts.len().max(1) {
                self.part_peaks[c][p] = 0.0;
            }
        }
        let crouch_target = if sh.crouch.load(Relaxed) { 1.0f32 } else { 0.0 };
        let solo = sh.solo.load(Relaxed);
        let any_part_solo = sh.part_solo.iter().any(|w| w.iter().any(|x| x.load(Relaxed) != 0));
        let any_solo = solo != 0 || any_part_solo;
        if !self.gain_init {
            self.fade = crouch_target;
            for ci in &song.channels {
                let c = (ci.channel - 1) as usize;
                let cv = sh.get_vol(c);
                let ch_solo = (solo >> c) & 1 != 0;
                for p in 0..ci.parts.len().max(1) {
                    self.part_crouch[c][p] = cv * sh.get_part_vol(c, p);
                    self.part_solo_mult[c][p] = if any_solo && !ch_solo && !sh.get_part_solo(c, p) { 0.0 } else { 1.0 };
                }
            }
            self.gain_init = true;
        }

        let run_step = 1.0 / (0.012 * rate_f);
        let mute_step = 1.0 / (0.02 * rate_f);
        let mut done = 0usize;
        while done < total {
            // transport
            if want == PLAYING {
                self.reset_done = false;
            } else if want == STOPPED && self.run <= 0.0 && !self.reset_done {
                self.reset_all();
                self.lim = 1.0;
            }
            let active = want == PLAYING || self.run > 0.0;
            let mut n = (total - done).min(64);
            if !active {
                for i in 0..n {
                    out[(done + i) * 2] = 0.0;
                    out[(done + i) * 2 + 1] = 0.0;
                }
                done += n;
                continue;
            }

            // loop jump
            if self.pos >= loop_end {
                for v in self.voices.iter_mut() {
                    v.held = false;
                    v.release();
                }
                self.pos = loop_start + (self.pos - loop_end);
                self.ev_idx = song.midi.events.partition_point(|e| e.t < loop_start);
                self.fill_idx = self.arrangement.as_ref().map_or(0, |a| a.fill_events.partition_point(|e| e.t < loop_start));
                self.cur_bar = song.bar_at_time(self.pos);
            }
            // barline crossing -> fade out sounding notes entering a muted bar
            let bar_now = song.bar_at_time(self.pos);
            if bar_now != self.cur_bar {
                self.cur_bar = bar_now;
                if let Some(arr) = &self.arrangement {
                    for v in self.voices.iter_mut() {
                        if v.active && v.kind == VoiceKind::Original && arr.is_muted(v.ch as usize, v.part as usize, bar_now) {
                            v.kind = VoiceKind::OriginalMuted;
                        }
                    }
                }
            }
            // events due now
            let crouch_mode = crouch_target > 0.5;
            while self.ev_idx < song.midi.events.len() && song.midi.events[self.ev_idx].t <= self.pos {
                let e = song.midi.events[self.ev_idx];
                self.ev_idx += 1;
                self.dispatch(e.ch as usize, e.kind, e.tick, crouch_mode);
            }
            while let Some(fe) = self.arrangement.as_ref().and_then(|a| a.fill_events.get(self.fill_idx).copied()) {
                if fe.t > self.pos {
                    break;
                }
                self.fill_idx += 1;
                if fe.is_on {
                    self.fill_note_on(fe, crouch_mode);
                } else {
                    self.fill_note_off(fe);
                }
            }
            // block length: stop at the next event, barline, or the loop end
            let mut until = loop_end;
            if let Some(e) = song.midi.events.get(self.ev_idx) {
                until = until.min(e.t);
            }
            if let Some(fe) = self.arrangement.as_ref().and_then(|a| a.fill_events.get(self.fill_idx)) {
                until = until.min(fe.t);
            }
            if let Some(b) = song.bars.get(self.cur_bar) {
                if b.time_end > self.pos {
                    until = until.min(b.time_end);
                }
            }
            let frames_to = (((until - self.pos) * rate_f as f64).ceil()).max(1.0) as usize;
            n = n.min(frames_to);

            // smoothing for this block
            let fstep = n as f32 / (0.4 * rate_f);
            if self.fade < crouch_target {
                self.fade = (self.fade + fstep).min(crouch_target);
            } else if self.fade > crouch_target {
                self.fade = (self.fade - fstep).max(crouch_target);
            }
            for ci in &song.channels {
                let c = (ci.channel - 1) as usize;
                let cv = sh.get_vol(c);
                let ch_solo = (solo >> c) & 1 != 0;
                let k = 1.0 - (-(n as f32) / (0.02 * rate_f)).exp();
                for p in 0..ci.parts.len().max(1) {
                    let target_c = cv * sh.get_part_vol(c, p);
                    let c0 = self.part_crouch[c][p];
                    self.part_crouch_g0[c][p] = c0;
                    self.part_crouch[c][p] = c0 + (target_c - c0) * k;

                    let target_s = if any_solo && !ch_solo && !sh.get_part_solo(c, p) { 0.0 } else { 1.0 };
                    let s0 = self.part_solo_mult[c][p];
                    self.part_solo_g0[c][p] = s0;
                    self.part_solo_mult[c][p] = s0 + (target_s - s0) * k;
                }
            }

            let mut ml = [0f32; 64];
            let mut mr = [0f32; 64];
            let adsr_inc = 44100.0 / rate_f as f64;
            let f = self.fade;
            for v in self.voices.iter_mut() {
                if !v.active {
                    continue;
                }
                let ch = v.ch as usize;
                let part = v.part as usize;
                let cs = self.chans[ch];
                let Some(smp) = song.samples.get(v.sample as usize) else {
                    v.active = false;
                    continue;
                };
                let bend = (cs.bend as f32 / 8192.0) * v.bend_range;
                let ratio = v.ratio * (bend as f64 / 12.0).exp2() * adsr_inc;
                let champ = cs.cc7 as f32 / 127.0 * cs.cc11 as f32 / 127.0;
                let pan = (cs.pan as i32 - 64 + v.pan_off + 64).clamp(0, 127) as f32 / 127.0;
                let ang = pan * std::f32::consts::FRAC_PI_2;
                let (pl, pr) = (ang.cos() * std::f32::consts::SQRT_2, ang.sin() * std::f32::consts::SQRT_2);
                let c0 = self.part_crouch_g0[ch][part];
                let dc = (self.part_crouch[ch][part] - c0) / n as f32;
                let s0 = self.part_solo_g0[ch][part];
                let ds = (self.part_solo_mult[ch][part] - s0) / n as f32;
                let base_amp = v.amp * champ;
                let len = smp.len as f64;
                let mut pk = 0f32;
                for i in 0..n {
                    v.adsr_acc += adsr_inc;
                    while v.adsr_acc >= 1.0 {
                        v.adsr_acc -= 1.0;
                        v.step_adsr();
                    }
                    if !v.active {
                        break;
                    }
                    let ip = v.pos as usize;
                    let fr = (v.pos - ip as f64) as f32;
                    let a = smp.pcm[ip];
                    let b = smp.pcm[ip + 1];
                    let sig = (a + (b - a) * fr) * (v.env as f32 / 32768.0) * base_amp;
                    let cv_pv = c0 + dc * (i as f32 + 1.0);
                    let sm = s0 + ds * (i as f32 + 1.0);
                    let mode_gain = match v.kind {
                        VoiceKind::Original => (1.0 - f) + f * cv_pv,
                        VoiceKind::OriginalMuted => {
                            if v.mute_ramp > 0.0 {
                                v.mute_ramp = (v.mute_ramp - mute_step).max(0.0);
                            }
                            (1.0 - f) + f * cv_pv * v.mute_ramp
                        }
                        VoiceKind::Fill => f * cv_pv,
                    };
                    let vis = match v.kind {
                        VoiceKind::Original => 1.0,
                        VoiceKind::OriginalMuted => (1.0 - f) + f * v.mute_ramp,
                        VoiceKind::Fill => f,
                    };
                    pk = pk.max(sig.abs() * vis);
                    let g = sig * mode_gain * sm;
                    ml[i] += g * pl;
                    mr[i] += g * pr;
                    v.pos += ratio;
                    if v.pos >= len {
                        match smp.loop_start {
                            Some(ls) if (ls as f64) < len => {
                                let ll = len - ls as f64;
                                while v.pos >= len {
                                    v.pos -= ll;
                                }
                            }
                            _ => {
                                v.active = false;
                                break;
                            }
                        }
                    }
                }
                if pk > peaks[ch] {
                    peaks[ch] = pk;
                }
                if pk > self.part_peaks[ch][part] {
                    self.part_peaks[ch][part] = pk;
                }
            }

            // run ramp, limiter, output
            for i in 0..n {
                let target = if want == PLAYING { 1.0 } else { 0.0 };
                if self.run < target {
                    self.run = (self.run + run_step).min(target);
                } else if self.run > target {
                    self.run = (self.run - run_step).max(target);
                }
                let mut l = ml[i] * 0.5 * self.run;
                let mut r = mr[i] * 0.5 * self.run;
                if self.limiter {
                    let pk = l.abs().max(r.abs());
                    let need = if pk > 0.9 { 0.9 / pk } else { 1.0 };
                    if need < self.lim {
                        // fast attack (a few samples); the soft clip below catches the first peak
                        self.lim += (need - self.lim) * 0.4;
                    } else {
                        self.lim += (1.0 - self.lim) * (1.0 / (0.15 * rate_f));
                    }
                    l *= self.lim;
                    r *= self.lim;
                    l = soft(l);
                    r = soft(r);
                }
                out[(done + i) * 2] = l;
                out[(done + i) * 2 + 1] = r;
            }
            self.pos += n as f64 / rate_f as f64;
            done += n;
        }

        let decay = (-(total as f32) / (0.12 * rate_f)).exp();
        for c in 0..16 {
            self.act[c] = (self.act[c] * decay).max(peaks[c]);
            sh.activity[c].store(self.act[c].to_bits(), Relaxed);
        }
        for ci in &song.channels {
            let c = (ci.channel - 1) as usize;
            for p in 0..ci.parts.len() {
                self.part_act[c][p] = (self.part_act[c][p] * decay).max(self.part_peaks[c][p]);
                sh.part_activity[c][p].store(self.part_act[c][p].to_bits(), Relaxed);
            }
        }
        sh.pos.store(self.pos.to_bits(), Relaxed);
        sh.voices.store(self.voice_count() as u32, Relaxed);
    }
}

fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.9 {
        x
    } else {
        x.signum() * (0.9 + 0.1 * ((a - 0.9) / 0.1).tanh())
    }
}
