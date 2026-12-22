//! Standard MIDI file reader. Events are returned sorted by time in seconds (tempo map applied).

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    NoteOn { note: u8, vel: u8 },
    NoteOff { note: u8 },
    Program(u8),
    Cc { cc: u8, val: u8 },
    /// -8192..8191
    Bend(i16),
}

#[derive(Clone, Copy, Debug)]
pub struct Ev {
    pub t: f64,
    pub tick: u64,
    pub ch: u8,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub struct Midi {
    pub division: u16,
    pub events: Vec<Ev>,
    /// (tick, numerator, denom_power_of_2)
    pub time_sigs: Vec<(u64, u8, u8)>,
    /// (tick, time_at_tick_sec, usec_per_qn)
    pub tempo_segs: Vec<(u64, f64, f64)>,
    pub end_tick: u64,
    pub loop_start_tick: Option<u64>,
    pub loop_end_tick: Option<u64>,
    /// seconds
    pub loop_start: Option<f64>,
    pub loop_end: Option<f64>,
    /// time of the last event
    pub end: f64,
    pub cc99_values: Vec<u8>,
}

impl Midi {
    pub fn tick_to_time(&self, tick: u64) -> f64 {
        let idx = self.tempo_segs.partition_point(|s| s.0 <= tick);
        let (st, stime, us) = self.tempo_segs[idx.saturating_sub(1)];
        stime + (tick - st) as f64 * us / 1e6 / (self.division as f64)
    }

    pub fn time_to_tick(&self, t: f64) -> f64 {
        let t = t.max(0.0);
        let idx = self.tempo_segs.partition_point(|s| s.1 <= t);
        let (st, stime, us) = self.tempo_segs[idx.saturating_sub(1)];
        st as f64 + (t - stime).max(0.0) * 1e6 * (self.division as f64) / us
    }
}

fn vlq(b: &[u8], p: &mut usize) -> Result<u32, String> {
    let mut v: u32 = 0;
    for _ in 0..4 {
        let c = *b.get(*p).ok_or("MIDI data ends too early")?;
        *p += 1;
        v = (v << 7) | (c & 0x7F) as u32;
        if c < 0x80 {
            return Ok(v);
        }
    }
    Err("bad MIDI number".into())
}

pub fn parse(b: &[u8]) -> Result<Midi, String> {
    if b.len() < 14 || &b[0..4] != b"MThd" {
        return Err("not a MIDI file".into());
    }
    let hlen = u32::from_be_bytes([b[4], b[5], b[6], b[7]]) as usize;
    let ntracks = u16::from_be_bytes([b[10], b[11]]) as usize;
    let division = u16::from_be_bytes([b[12], b[13]]);
    if division == 0 || division & 0x8000 != 0 {
        return Err("unsupported MIDI time division".into());
    }
    let mut p = 8 + hlen;
    // (tick, order, event) and tempo changes (tick, usec per quarter)
    let mut raw: Vec<(u64, usize, u8, Kind)> = Vec::new();
    let mut tempos: Vec<(u64, u32)> = Vec::new();
    let mut time_sigs_raw: Vec<(u64, u8, u8)> = Vec::new();
    let mut order = 0usize;
    for _ in 0..ntracks {
        if b.get(p..p + 4) != Some(b"MTrk") {
            return Err("missing track header".into());
        }
        let len = u32::from_be_bytes(b.get(p + 4..p + 8).ok_or("track header truncated")?.try_into().unwrap()) as usize;
        let mut q = p + 8;
        let end = (q + len).min(b.len());
        p = q + len;
        let mut tick: u64 = 0;
        let mut status: u8 = 0;
        while q < end {
            tick += vlq(b, &mut q)? as u64;
            let first = *b.get(q).ok_or("MIDI data ends too early")?;
            if first & 0x80 != 0 {
                status = first;
                q += 1;
            } else if status == 0 {
                return Err("MIDI data starts without a status byte".into());
            }
            match status {
                0xFF => {
                    let ty = *b.get(q).ok_or("truncated meta event")?;
                    q += 1;
                    let l = vlq(b, &mut q)? as usize;
                    let data = b.get(q..q + l).ok_or("truncated meta event")?;
                    if ty == 0x51 && l == 3 {
                        tempos.push((tick, ((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32));
                    } else if ty == 0x58 && l >= 2 && data[0] > 0 {
                        time_sigs_raw.push((tick, data[0], data[1].min(6)));
                    }
                    q += l;
                    if ty == 0x2F {
                        break;
                    }
                }
                0xF0 | 0xF7 => {
                    let l = vlq(b, &mut q)? as usize;
                    q += l;
                }
                s => {
                    let ch = s & 15;
                    let kind = s >> 4;
                    let d1 = *b.get(q).ok_or("truncated event")?;
                    match kind {
                        0xC => {
                            q += 1;
                            raw.push((tick, order, ch, Kind::Program(d1 & 0x7F)));
                        }
                        0xD => {
                            q += 1;
                        }
                        0x8 | 0x9 | 0xA | 0xB | 0xE => {
                            let d2 = *b.get(q + 1).ok_or("truncated event")?;
                            q += 2;
                            let k = match kind {
                                0x8 => Some(Kind::NoteOff { note: d1 & 0x7F }),
                                0x9 => Some(if d2 == 0 { Kind::NoteOff { note: d1 & 0x7F } } else { Kind::NoteOn { note: d1 & 0x7F, vel: d2 & 0x7F } }),
                                0xB => Some(Kind::Cc { cc: d1 & 0x7F, val: d2 & 0x7F }),
                                0xE => Some(Kind::Bend((((d2 & 0x7F) as i16) << 7 | (d1 & 0x7F) as i16) - 8192)),
                                _ => None,
                            };
                            if let Some(k) = k {
                                raw.push((tick, order, ch, k));
                            }
                        }
                        _ => return Err("unknown MIDI event".into()),
                    }
                }
            }
            order += 1;
        }
    }
    raw.sort_by_key(|r| (r.0, r.1));
    tempos.sort_by_key(|t| t.0);
    time_sigs_raw.sort_by_key(|t| t.0);
    let mut time_sigs: Vec<(u64, u8, u8)> = Vec::new();
    for (tk, nn, dd) in time_sigs_raw {
        if let Some(last) = time_sigs.last_mut() {
            if last.0 == tk {
                *last = (tk, nn, dd);
                continue;
            }
        }
        time_sigs.push((tk, nn, dd));
    }
    if time_sigs.first().is_none_or(|t| t.0 > 0) {
        time_sigs.insert(0, (0, 4, 2));
    }
    // tick -> seconds
    let div = division as f64;
    let mut segs: Vec<(u64, f64, f64)> = vec![(0, 0.0, 500_000.0)]; // (tick, time at tick, usec per qn)
    for &(tk, us) in &tempos {
        let (lt, ltime, lus) = *segs.last().unwrap();
        if tk == lt {
            segs.last_mut().unwrap().2 = us as f64;
        } else {
            segs.push((tk, ltime + (tk - lt) as f64 * lus / 1e6 / div, us as f64));
        }
    }
    let mut events = Vec::with_capacity(raw.len());
    let mut si = 0usize;
    let mut loop_start = None;
    let mut loop_end = None;
    let mut loop_start_tick = None;
    let mut loop_end_tick = None;
    let mut cc99_values = Vec::new();
    for (tk, _, ch, kind) in raw {
        while si + 1 < segs.len() && segs[si + 1].0 <= tk {
            si += 1;
        }
        let (st, stime, us) = segs[si];
        let t = stime + (tk - st) as f64 * us / 1e6 / div;
        if let Kind::Cc { cc: 99, val } = kind {
            if !cc99_values.contains(&val) {
                cc99_values.push(val);
            }
            if val == 20 && loop_start.is_none() {
                loop_start = Some(t);
                loop_start_tick = Some(tk);
            } else if val == 30 {
                loop_end = Some(t);
                loop_end_tick = Some(tk);
            }
        }
        events.push(Ev { t, tick: tk, ch, kind });
    }
    let end_tick = events.last().map(|e| e.tick).unwrap_or(0);
    let end = events.last().map(|e| e.t).unwrap_or(0.0);
    Ok(Midi {
        division,
        events,
        time_sigs,
        tempo_segs: segs,
        end_tick,
        loop_start_tick,
        loop_end_tick,
        loop_start,
        loop_end,
        end,
        cc99_values,
    })
}
