//! Song arrangement: per-part bar muting, pattern filling, and immutable audio-thread data.

use crate::midi::Kind;
use crate::song::Song;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarState {
    Original,
    Muted,
    Filled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub first_bar: usize,
    pub bar_count: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct PartNote {
    pub note: u8,
    pub vel: u8,
    pub prog: u8,
    pub offset: i64,
    pub len_ticks: u64,
}

#[derive(Clone, Debug)]
pub struct PartNotes {
    pub bars: Vec<Vec<PartNote>>,
    pub default_pattern: Pattern,
}

#[derive(Clone, Debug)]
pub struct SongNotes {
    pub ch_notes: [Vec<PartNotes>; 16],
}

fn round_to_10(v: i64) -> i64 {
    if v >= 0 {
        ((v + 5) / 10) * 10
    } else {
        ((v - 5) / 10) * 10
    }
}

impl SongNotes {
    pub fn extract(song: &Song) -> SongNotes {
        let num_bars = song.bars.len();
        let song_end_tick = song.bars.last().map(|b| b.tick_end).unwrap_or(song.midi.end_tick);
        let mut ch_notes: [Vec<PartNotes>; 16] = std::array::from_fn(|_| Vec::new());
        for ci in &song.channels {
            let c = (ci.channel - 1) as usize;
            ch_notes[c] = (0..ci.parts.len())
                .map(|_| PartNotes {
                    bars: vec![Vec::new(); num_bars],
                    default_pattern: Pattern { first_bar: 0, bar_count: 1 },
                })
                .collect();
        }

        struct OpenNote {
            tick_on: u64,
            vel: u8,
            prog: u8,
            bar: usize,
            parts: Vec<u8>,
        }

        let mut open: Vec<Vec<OpenNote>> = (0..16 * 128).map(|_| Vec::new()).collect();
        let mut prog = [0u8; 16];

        for e in &song.midi.events {
            let c = e.ch as usize;
            match e.kind {
                Kind::Program(p) => prog[c] = p,
                Kind::NoteOn { note, vel } => {
                    if ch_notes[c].is_empty() {
                        continue;
                    }
                    let mut parts = Vec::new();
                    if let Some(Some(rp)) = song.programs.get(prog[c] as usize) {
                        if rp.drum {
                            if note >= rp.first {
                                let t_idx = (note - rp.first) as usize;
                                if let Some(part) = song.part_for(c, prog[c], t_idx) {
                                    parts.push(part);
                                }
                            }
                        } else {
                            for (t_idx, t) in rp.tones.iter().enumerate() {
                                if let Some(t) = t {
                                    if t.lo <= note && note <= t.hi {
                                        if let Some(part) = song.part_for(c, prog[c], t_idx) {
                                            if !parts.contains(&part) {
                                                parts.push(part);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !parts.is_empty() {
                        let bar = song.bar_of_note(e.tick);
                        open[c * 128 + note as usize].push(OpenNote {
                            tick_on: e.tick,
                            vel,
                            prog: prog[c],
                            bar,
                            parts,
                        });
                    }
                }
                Kind::NoteOff { note } => {
                    let slot = &mut open[c * 128 + note as usize];
                    if !slot.is_empty() {
                        let on = slot.remove(0);
                        let len_ticks = e.tick.saturating_sub(on.tick_on);
                        let offset = on.tick_on as i64 - song.bars[on.bar].tick_start as i64;
                        for p in on.parts {
                            if let Some(pn) = ch_notes[c].get_mut(p as usize) {
                                pn.bars[on.bar].push(PartNote {
                                    note,
                                    vel: on.vel,
                                    prog: on.prog,
                                    offset,
                                    len_ticks,
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        for (idx, slot) in open.into_iter().enumerate() {
            let c = idx / 128;
            let note = (idx % 128) as u8;
            for on in slot {
                let len_ticks = song_end_tick.saturating_sub(on.tick_on);
                let offset = on.tick_on as i64 - song.bars[on.bar].tick_start as i64;
                for p in on.parts {
                    if let Some(pn) = ch_notes[c].get_mut(p as usize) {
                        pn.bars[on.bar].push(PartNote {
                            note,
                            vel: on.vel,
                            prog: on.prog,
                            offset,
                            len_ticks,
                        });
                    }
                }
            }
        }

        for ch in &mut ch_notes {
            for pn in ch.iter_mut() {
                let mut counts: HashMap<Vec<(u8, i64)>, (usize, usize, usize)> = HashMap::new();
                for (bar_idx, bar_notes) in pn.bars.iter().enumerate() {
                    if bar_notes.is_empty() {
                        continue;
                    }
                    let mut sig: Vec<(u8, i64)> = bar_notes.iter().map(|n| (n.note, round_to_10(n.offset))).collect();
                    sig.sort_unstable();
                    let entry = counts.entry(sig).or_insert((0, bar_notes.len(), bar_idx));
                    entry.0 += 1;
                }
                if let Some((_, (_, _, best_bar))) = counts
                    .into_iter()
                    .max_by(|(_, a), (_, b)| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)).then_with(|| b.2.cmp(&a.2)))
                {
                    pn.default_pattern = Pattern { first_bar: best_bar, bar_count: 1 };
                }
            }
        }

        SongNotes { ch_notes }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartArrange {
    pub bars: Vec<BarState>,
    pub pattern: Pattern,
    pub default_pattern: Pattern,
}

impl PartArrange {
    pub fn new(num_bars: usize, default_pattern: Pattern) -> Self {
        Self {
            bars: vec![BarState::Original; num_bars],
            pattern: default_pattern,
            default_pattern,
        }
    }

    pub fn has_timeline_edits(&self) -> bool {
        self.bars.iter().any(|&b| b != BarState::Original)
    }

    pub fn reset(&mut self) {
        self.bars.fill(BarState::Original);
        self.pattern = self.default_pattern;
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FillEvent {
    pub t: f64,
    pub ch: u8,
    pub part: u8,
    pub prog: u8,
    pub note: u8,
    pub vel: u8,
    pub is_on: bool,
}

#[derive(Debug)]
pub struct Arrangement {
    pub muted: [Vec<Vec<bool>>; 16],
    pub fill_events: Vec<FillEvent>,
}

impl Arrangement {
    pub fn is_muted(&self, ch0: usize, part: usize, bar: usize) -> bool {
        self.muted
            .get(ch0)
            .and_then(|ps| ps.get(part))
            .and_then(|bs| bs.get(bar))
            .copied()
            .unwrap_or(false)
    }

    pub fn build(song: &Song, notes: &SongNotes, part_arranges: &[Vec<PartArrange>]) -> Arc<Arrangement> {
        let num_bars = song.bars.len();
        let song_end_tick = song.bars.last().map(|b| b.tick_end).unwrap_or(song.midi.end_tick);
        let mut muted: [Vec<Vec<bool>>; 16] = std::array::from_fn(|_| Vec::new());
        let mut fill_events = Vec::new();

        for (ci_idx, ci) in song.channels.iter().enumerate() {
            let c = (ci.channel - 1) as usize;
            let pa_list = &part_arranges[ci_idx];
            muted[c].reserve(ci.parts.len());

            for (pi, pa) in pa_list.iter().enumerate() {
                let m_bars: Vec<bool> = (0..num_bars).map(|b| pa.bars.get(b).copied() == Some(BarState::Muted)).collect();
                muted[c].push(m_bars);

                let p_notes = &notes.ch_notes[c][pi];
                let pat_len = (pa.pattern.bar_count as usize).max(1);
                let mut run_idx = 0usize;

                for b in 0..num_bars {
                    if pa.bars.get(b).copied() == Some(BarState::Filled) && ci.parts[pi].bar_hits.get(b).copied().unwrap_or(0) == 0 {
                        let src_bar = (pa.pattern.first_bar + (run_idx % pat_len)).min(num_bars.saturating_sub(1));
                        run_idx += 1;
                        let target_bar = &song.bars[b];
                        let target_len = (target_bar.tick_end - target_bar.tick_start) as i64;
                        for n in &p_notes.bars[src_bar] {
                            if n.offset >= target_len {
                                continue;
                            }
                            let on_tick = (target_bar.tick_start as i64 + n.offset).max(0) as u64;
                            let off_tick = (target_bar.tick_start as i64 + n.offset + n.len_ticks as i64)
                                .max(on_tick as i64) as u64;
                            let off_tick = off_tick.min(song_end_tick);
                            let on_t = song.midi.tick_to_time(on_tick);
                            let off_t = song.midi.tick_to_time(off_tick).min(song.loop_end).max(on_t);
                            fill_events.push(FillEvent {
                                t: on_t,
                                ch: c as u8,
                                part: pi as u8,
                                prog: n.prog,
                                note: n.note,
                                vel: n.vel,
                                is_on: true,
                            });
                            fill_events.push(FillEvent {
                                t: off_t,
                                ch: c as u8,
                                part: pi as u8,
                                prog: n.prog,
                                note: n.note,
                                vel: 0,
                                is_on: false,
                            });
                        }
                    } else {
                        run_idx = 0;
                    }
                }
            }
        }

        fill_events.sort_by(|a, b| a.t.total_cmp(&b.t).then_with(|| a.is_on.cmp(&b.is_on)));

        Arc::new(Arrangement { muted, fill_events })
    }
}
