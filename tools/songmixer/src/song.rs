//! A song ready to play: parsed MIDI + the bank's tones + decoded samples.

use crate::bank::{self, Bank, Sample};
use crate::midi::{self, Kind, Midi};
use std::collections::HashMap;

pub const MAX_PARTS: usize = 256;

#[derive(Clone, Debug)]
pub struct RtTone {
    pub lo: u8,
    pub hi: u8,
    pub root: u8,
    pub fine: i8,
    pub sample: u32,
    pub adsr1: u16,
    pub adsr2: u16,
    pub vol: u8,
    pub pan: u8,
    pub bend_range: u8,
    pub addr: u32,
}

#[derive(Clone, Debug)]
pub struct RtProgram {
    pub drum: bool,
    pub vol: u8,
    pub pan: u8,
    pub first: u8,
    pub tones: Vec<Option<RtTone>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub tick_start: u64,
    pub tick_end: u64,
    pub time_start: f64,
    pub time_end: f64,
}

#[derive(Clone, Debug)]
pub struct PartInfo {
    pub default_name: String,
    pub samples: Vec<u32>,
    pub lo: u8,
    pub hi: u8,
    pub hits: u32,
    pub bar_hits: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct ChannelInfo {
    /// 1..16
    pub channel: u8,
    pub default_name: String,
    pub drum: bool,
    pub notes: u32,
    pub parts: Vec<PartInfo>,
}

#[derive(Debug)]
pub struct Song {
    pub id: String,
    pub bank_name: String,
    pub midi: Midi,
    pub programs: Vec<Option<RtProgram>>,
    pub samples: Vec<Sample>,
    pub channels: Vec<ChannelInfo>,
    pub bars: Vec<Bar>,
    /// Per-channel lookup: tone_part[ch0][prog][t_idx] -> Some(part_idx)
    pub tone_part: [Vec<Vec<Option<u8>>>; 16],
    pub note_count: u32,
    /// every note that found no tone: (channel 1..16, program, note), each distinct one once
    pub misses: Vec<(u8, u8, u8)>,
    pub miss_count: u32,
    pub loop_markers: bool,
    pub loop_start: f64,
    pub loop_end: f64,
}

pub fn note_name(note: u8) -> String {
    const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let oct = (note as i32 / 12) - 1;
    format!("{}{oct}", NAMES[(note % 12) as usize])
}

pub fn format_note_range(lo: u8, hi: u8) -> String {
    if lo == hi {
        format!("Note {}", note_name(lo))
    } else {
        format!("{} to {}", note_name(lo), note_name(hi))
    }
}

struct HitTone {
    prog: u8,
    t_idx: usize,
    addr: u32,
    lo: u8,
    hi: u8,
    root: u8,
    pan: u8,
    play_lo: u8,
    play_hi: u8,
    hits: u32,
}

fn uf_find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn uf_union(parent: &mut [usize], a: usize, b: usize) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}

fn bar_of_note_in(bars: &[Bar], tick: u64) -> usize {
    if bars.is_empty() {
        return 0;
    }
    let idx = bars.partition_point(|b| b.tick_end <= tick);
    let b = idx.min(bars.len() - 1);
    if b + 1 < bars.len() && bars[b].tick_end.saturating_sub(tick) <= 40 {
        b + 1
    } else {
        b
    }
}

impl Song {
    pub fn build(id: &str, bank_name: &str, mid: &[u8], hd: &[u8], bd: &[u8]) -> Result<Song, String> {
        let midi = midi::parse(mid).map_err(|e| format!("{id}.mid: {e}"))?;
        let bank = Bank::parse(hd).map_err(|e| format!("{bank_name}.hd: {e}"))?;

        // Walk the events once: programs in use, notes per channel, misses, tone hits.
        let mut prog = [0u8; 16];
        let mut used_progs: Vec<u8> = Vec::new();
        let mut notes = [0u32; 16];
        let mut note_sum = [0u64; 16];
        let mut drum_notes = [0u32; 16];
        let mut misses: Vec<(u8, u8, u8)> = Vec::new();
        let mut miss_count = 0u32;
        let mut note_count = 0u32;
        let mut max_note_on_tick = 0u64;
        let mut tone_hits: [HashMap<(u8, usize), (u8, u8, u32)>; 16] = std::array::from_fn(|_| HashMap::new());
        for e in &midi.events {
            let c = e.ch as usize;
            match e.kind {
                Kind::Program(p) => {
                    prog[c] = p;
                    if !used_progs.contains(&p) {
                        used_progs.push(p);
                    }
                }
                Kind::NoteOn { note, .. } => {
                    max_note_on_tick = max_note_on_tick.max(e.tick);
                    if !used_progs.contains(&prog[c]) {
                        used_progs.push(prog[c]);
                    }
                    note_count += 1;
                    notes[c] += 1;
                    note_sum[c] += note as u64;
                    let mut hit_any = false;
                    if let Some(Some(p)) = bank.programs.get(prog[c] as usize) {
                        if p.drum {
                            drum_notes[c] += 1;
                            if note >= p.first && note <= p.last {
                                let t_idx = (note - p.first) as usize;
                                if matches!(p.tones.get(t_idx), Some(Some(_))) {
                                    hit_any = true;
                                    let entry = tone_hits[c].entry((prog[c], t_idx)).or_insert((note, note, 0));
                                    entry.0 = entry.0.min(note);
                                    entry.1 = entry.1.max(note);
                                    entry.2 += 1;
                                }
                            }
                        } else {
                            for (t_idx, t) in p.tones.iter().enumerate() {
                                if let Some(t) = t {
                                    if t.lo <= note && note <= t.hi {
                                        hit_any = true;
                                        let entry = tone_hits[c].entry((prog[c], t_idx)).or_insert((note, note, 0));
                                        entry.0 = entry.0.min(note);
                                        entry.1 = entry.1.max(note);
                                        entry.2 += 1;
                                    }
                                }
                            }
                        }
                    }
                    if !hit_any {
                        miss_count += 1;
                        let m = (e.ch + 1, prog[c], note);
                        if !misses.contains(&m) {
                            misses.push(m);
                        }
                    }
                }
                _ => {}
            }
        }

        // Decode every sample used by those programs, once.
        let mut samples: Vec<Sample> = Vec::new();
        let mut by_addr: HashMap<u32, u32> = HashMap::new();
        let mut programs: Vec<Option<RtProgram>> = vec![None; bank.programs.len()];
        for &p in &used_progs {
            let Some(Some(src)) = bank.programs.get(p as usize) else { continue };
            let mut tones = Vec::with_capacity(src.tones.len());
            for t in &src.tones {
                let Some(t) = t else {
                    tones.push(None);
                    continue;
                };
                let idx = match by_addr.get(&t.addr) {
                    Some(&i) => Some(i),
                    None => match bank::decode_adpcm(bd, t.addr as usize) {
                        Ok(s) => {
                            samples.push(s);
                            let i = samples.len() as u32 - 1;
                            by_addr.insert(t.addr, i);
                            Some(i)
                        }
                        Err(_) => None,
                    },
                };
                tones.push(idx.map(|sample| RtTone {
                    lo: t.lo,
                    hi: t.hi,
                    root: t.root,
                    fine: t.fine,
                    sample,
                    adsr1: t.adsr1,
                    adsr2: t.adsr2,
                    vol: t.vol,
                    pan: t.pan,
                    bend_range: t.bend_range,
                    addr: t.addr,
                }));
            }
            programs[p as usize] = Some(RtProgram { drum: src.drum, vol: src.vol, pan: src.pan, first: src.first, tones });
        }

        let mut channels = Vec::new();
        let mut tone_part: [Vec<Vec<Option<u8>>>; 16] = std::array::from_fn(|_| Vec::new());
        for c in 0..16 {
            if notes[c] == 0 {
                continue;
            }
            let mut hit_list: Vec<HitTone> = Vec::new();
            for (&(p, t_idx), &(play_lo, play_hi, hits)) in &tone_hits[c] {
                let Some(Some(bp)) = bank.programs.get(p as usize) else { continue };
                let Some(Some(bt)) = bp.tones.get(t_idx) else { continue };
                let has_rt = programs
                    .get(p as usize)
                    .and_then(|rp| rp.as_ref())
                    .and_then(|rp| rp.tones.get(t_idx))
                    .and_then(|rt| rt.as_ref())
                    .is_some();
                if !has_rt {
                    continue;
                }
                hit_list.push(HitTone {
                    prog: p,
                    t_idx,
                    addr: bt.addr,
                    lo: bt.lo,
                    hi: bt.hi,
                    root: bt.root,
                    pan: bt.pan,
                    play_lo,
                    play_hi,
                    hits,
                });
            }

            let mut parent: Vec<usize> = (0..hit_list.len()).collect();
            for i in 0..hit_list.len() {
                for j in (i + 1)..hit_list.len() {
                    let a = &hit_list[i];
                    let b = &hit_list[j];
                    let same_addr = a.addr == b.addr;
                    let stereo_pair = a.prog == b.prog
                        && a.lo == b.lo
                        && a.hi == b.hi
                        && a.root == b.root
                        && a.pan != 64
                        && b.pan != 64
                        && (a.pan as i32 + b.pan as i32 - 128).abs() <= 2;
                    if same_addr || stereo_pair {
                        uf_union(&mut parent, i, j);
                    }
                }
            }

            let mut by_root: HashMap<usize, Vec<usize>> = HashMap::new();
            for i in 0..hit_list.len() {
                let r = uf_find(&mut parent, i);
                by_root.entry(r).or_default().push(i);
            }

            struct Group {
                samples: Vec<u32>,
                lo: u8,
                hi: u8,
                hits: u32,
                tone_refs: Vec<(u8, usize)>,
            }
            let mut groups: Vec<Group> = by_root
                .into_values()
                .map(|idxs| {
                    let mut addrs: Vec<u32> = Vec::with_capacity(idxs.len());
                    let mut lo = u8::MAX;
                    let mut hi = 0u8;
                    let mut hits = 0u32;
                    let mut tone_refs = Vec::with_capacity(idxs.len());
                    for idx in idxs {
                        let ht = &hit_list[idx];
                        addrs.push(ht.addr);
                        lo = lo.min(ht.play_lo);
                        hi = hi.max(ht.play_hi);
                        hits += ht.hits;
                        tone_refs.push((ht.prog, ht.t_idx));
                    }
                    addrs.sort_unstable();
                    addrs.dedup();
                    Group { samples: addrs, lo, hi, hits, tone_refs }
                })
                .collect();

            groups.sort_by_key(|g| (g.lo, g.samples[0]));
            if groups.len() > MAX_PARTS {
                return Err(format!("{id}: channel {} has {} parts (max {MAX_PARTS})", c + 1, groups.len()));
            }

            let base_names: Vec<String> = groups.iter().map(|g| format_note_range(g.lo, g.hi)).collect();
            let mut counts: HashMap<String, usize> = HashMap::new();
            for name in &base_names {
                *counts.entry(name.clone()).or_insert(0) += 1;
            }
            let mut seen: HashMap<String, usize> = HashMap::new();
            let mut parts: Vec<PartInfo> = Vec::with_capacity(groups.len());
            tone_part[c].resize_with(programs.len(), Vec::new);
            for (part_idx, (g, base)) in groups.into_iter().zip(base_names).enumerate() {
                for (p, t_idx) in g.tone_refs {
                    if let Some(Some(rp)) = programs.get(p as usize) {
                        let table = &mut tone_part[c][p as usize];
                        if table.is_empty() {
                            table.resize(rp.tones.len(), None);
                        }
                        if t_idx < table.len() {
                            table[t_idx] = Some(part_idx as u8);
                        }
                    }
                }
                let default_name = if counts[&base] > 1 {
                    let n = seen.entry(base.clone()).or_insert(0);
                    *n += 1;
                    format!("{base} ({n})")
                } else {
                    base
                };
                parts.push(PartInfo {
                    default_name,
                    samples: g.samples,
                    lo: g.lo,
                    hi: g.hi,
                    hits: g.hits,
                    bar_hits: Vec::new(),
                });
            }

            let drum = drum_notes[c] * 2 > notes[c];
            let avg = note_sum[c] / notes[c] as u64;
            let band = if avg < 48 { "low" } else if avg < 72 { "mid" } else { "high" };
            let name = if drum { "Drum kit".to_string() } else { format!("Instrument {} ({band})", c + 1) };
            channels.push(ChannelInfo { channel: c as u8 + 1, default_name: name, drum, notes: notes[c], parts });
        }

        let mut bars = Vec::new();
        let mut cur_tick = 0u64;
        let mut ts_idx = 0usize;
        while cur_tick < midi.end_tick || cur_tick <= max_note_on_tick || bars.is_empty() {
            while ts_idx + 1 < midi.time_sigs.len() && midi.time_sigs[ts_idx + 1].0 <= cur_tick {
                ts_idx += 1;
            }
            let (_, num, dd) = midi.time_sigs[ts_idx];
            let bar_len = ((num as u64 * midi.division as u64 * 4) >> dd).max(1);
            let mut tick_end = cur_tick + bar_len;
            if let Some(&(next_tk, _, _)) = midi.time_sigs.get(ts_idx + 1) {
                if next_tk > cur_tick && next_tk < tick_end {
                    tick_end = next_tk;
                }
            }
            let time_start = midi.tick_to_time(cur_tick);
            let time_end = midi.tick_to_time(tick_end);
            bars.push(Bar { tick_start: cur_tick, tick_end, time_start, time_end });
            cur_tick = tick_end;
        }

        let mut ch_to_ci = [None; 16];
        for (i, ci) in channels.iter_mut().enumerate() {
            ch_to_ci[(ci.channel - 1) as usize] = Some(i);
            for p in &mut ci.parts {
                p.bar_hits.resize(bars.len(), 0);
            }
        }
        let mut p_cur = [0u8; 16];
        for e in &midi.events {
            let c = e.ch as usize;
            match e.kind {
                Kind::Program(p) => p_cur[c] = p,
                Kind::NoteOn { note, .. } => {
                    let Some(ci_idx) = ch_to_ci[c] else { continue };
                    let Some(Some(rp)) = programs.get(p_cur[c] as usize) else { continue };
                    let bar = bar_of_note_in(&bars, e.tick);
                    if rp.drum {
                        if note >= rp.first {
                            let t_idx = (note - rp.first) as usize;
                            if matches!(rp.tones.get(t_idx), Some(Some(_))) {
                                if let Some(part) = tone_part[c].get(p_cur[c] as usize).and_then(|v| v.get(t_idx)).copied().flatten() {
                                    channels[ci_idx].parts[part as usize].bar_hits[bar] += 1;
                                }
                            }
                        }
                    } else {
                        for (t_idx, t) in rp.tones.iter().enumerate() {
                            if let Some(t) = t {
                                if t.lo <= note && note <= t.hi {
                                    if let Some(part) = tone_part[c].get(p_cur[c] as usize).and_then(|v| v.get(t_idx)).copied().flatten() {
                                        channels[ci_idx].parts[part as usize].bar_hits[bar] += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        let loop_markers = midi.loop_start.is_some() || midi.loop_end.is_some();
        let loop_start = midi.loop_start.unwrap_or(0.0);
        let loop_end = midi.loop_end.unwrap_or(midi.end);
        Ok(Song {
            id: id.to_string(),
            bank_name: bank_name.to_string(),
            midi,
            programs,
            samples,
            channels,
            bars,
            tone_part,
            note_count,
            misses,
            miss_count,
            loop_markers,
            loop_start,
            loop_end,
        })
    }

    pub fn length(&self) -> f64 {
        self.loop_end
    }

    pub fn part_for(&self, ch0: usize, prog: u8, t_idx: usize) -> Option<u8> {
        self.tone_part.get(ch0)?.get(prog as usize)?.get(t_idx).copied().flatten()
    }

    pub fn bar_of_note(&self, tick: u64) -> usize {
        bar_of_note_in(&self.bars, tick)
    }

    pub fn bar_at_time(&self, t: f64) -> usize {
        if self.bars.is_empty() {
            return 0;
        }
        let idx = self.bars.partition_point(|b| b.time_end <= t);
        idx.min(self.bars.len() - 1)
    }
}
