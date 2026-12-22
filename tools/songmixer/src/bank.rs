//! Sound bank (.hd / .bd) reader and PS ADPCM decoder.

#[derive(Clone, Debug)]
pub struct Tone {
    pub lo: u8,
    pub hi: u8,
    pub root: u8,
    pub fine: i8,
    /// byte address of the sample in the .bd
    pub addr: u32,
    pub adsr1: u16,
    pub adsr2: u16,
    pub vol: u8,
    pub pan: u8,
    pub bend_range: u8,
    pub flags: u8,
}

#[derive(Clone, Debug)]
pub struct Program {
    pub drum: bool,
    pub vol: u8,
    pub pan: u8,
    /// first note of a kit
    pub first: u8,
    pub last: u8,
    /// `None` = empty tone (address 0xFFFF)
    pub tones: Vec<Option<Tone>>,
}

#[derive(Clone, Debug)]
pub struct Bank {
    pub programs: Vec<Option<Program>>,
}

fn u16le(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or_else(|| "sound bank (.hd) is too short".to_string())
}

impl Bank {
    pub fn parse(h: &[u8]) -> Result<Bank, String> {
        if h.len() < 0x20 || &h[12..16] != b"SShd" {
            return Err("not a sound bank header".into());
        }
        let base = u16le(h, 0x10)? as usize;
        let n = u16le(h, base)? as usize + 1;
        let mut programs = Vec::with_capacity(n);
        for i in 0..n {
            let off = u16le(h, base + 2 + 2 * i)?;
            if off == 0xFFFF {
                programs.push(None);
                continue;
            }
            let p = base + off as usize;
            let head = h.get(p..p + 8).ok_or("program header out of range")?;
            let drum = head[0] == 0xFF;
            let (first, last) = (head[6], head[7]);
            let count = if drum {
                if last < first {
                    return Err("bad drum kit range".into());
                }
                (last - first) as usize + 1
            } else {
                (head[0] & 0x7F) as usize + 1
            };
            let mut tones = Vec::with_capacity(count);
            for k in 0..count {
                let t = h.get(p + 8 + 16 * k..p + 24 + 16 * k).ok_or("tone out of range")?;
                let a = u16::from_le_bytes([t[4], t[5]]);
                if a == 0xFFFF {
                    tones.push(None);
                    continue;
                }
                tones.push(Some(Tone {
                    lo: t[0],
                    hi: t[1],
                    root: t[2],
                    fine: t[3] as i8,
                    addr: a as u32 * 8,
                    adsr1: u16::from_le_bytes([t[6], t[7]]),
                    adsr2: u16::from_le_bytes([t[8], t[9]]),
                    vol: t[11],
                    pan: t[12],
                    bend_range: t[13],
                    flags: t[15],
                }));
            }
            programs.push(Some(Program { drum, vol: head[1], pan: head[2], first, last, tones }));
        }
        Ok(Bank { programs })
    }

    /// The tones that sound for `note` in program `prog` (layers). Empty = a miss.
    pub fn tones_for(&self, prog: u8, note: u8) -> Vec<&Tone> {
        let mut out = Vec::new();
        if let Some(Some(p)) = self.programs.get(prog as usize) {
            if p.drum {
                if note >= p.first && note <= p.last {
                    if let Some(Some(t)) = p.tones.get((note - p.first) as usize) {
                        out.push(t);
                    }
                }
            } else {
                for t in p.tones.iter().flatten() {
                    if t.lo <= note && note <= t.hi {
                        out.push(t);
                    }
                }
            }
        }
        out
    }
}

/// A decoded sample, with one guard frame at the end for interpolation.
#[derive(Clone, Debug)]
pub struct Sample {
    pub pcm: Vec<f32>,
    /// number of real frames (pcm.len() - 1)
    pub len: usize,
    pub loop_start: Option<usize>,
}

const F0: [i32; 5] = [0, 60, 115, 98, 122];
const F1: [i32; 5] = [0, 0, -52, -55, -60];

pub fn decode_adpcm(bd: &[u8], addr: usize) -> Result<Sample, String> {
    if addr >= bd.len() {
        return Err("sample address is outside the .bd".into());
    }
    let mut out: Vec<i16> = Vec::new();
    let (mut h1, mut h2) = (0i32, 0i32);
    let mut loop_start = None;
    let mut repeat = false;
    let mut o = addr;
    let mut ended = false;
    while o + 16 <= bd.len() && out.len() < 28 * 40000 {
        let blk = &bd[o..o + 16];
        let mut shift = (blk[0] & 15) as u32;
        if shift > 12 {
            shift = 9;
        }
        let filter = ((blk[0] >> 4) as usize).min(4);
        let flags = blk[1];
        if flags & 4 != 0 {
            loop_start = Some(out.len());
        }
        for i in 0..28 {
            let byte = blk[2 + i / 2];
            let nib = if i & 1 != 0 { byte >> 4 } else { byte & 15 } as i32;
            let s = (((nib << 12) as i16) as i32) >> shift;
            let pred = (h1 * F0[filter] + h2 * F1[filter] + 32) >> 6;
            let v = (s + pred).clamp(-32768, 32767);
            h2 = h1;
            h1 = v;
            out.push(v as i16);
        }
        o += 16;
        if flags & 1 != 0 {
            repeat = flags & 2 != 0;
            ended = true;
            break;
        }
    }
    if !ended && out.is_empty() {
        return Err("empty sample".into());
    }
    let len = out.len();
    let loop_start = if repeat { Some(loop_start.unwrap_or(0)) } else { None };
    let mut pcm: Vec<f32> = out.iter().map(|&v| v as f32 / 32768.0).collect();
    pcm.push(match loop_start {
        Some(ls) => pcm[ls],
        None => 0.0,
    });
    Ok(Sample { pcm, len, loop_start })
}

/// Which bank files a song uses. `has` tells whether `<name>.hd` exists in the archive.
pub fn bank_name(song: &str, has: &dyn Fn(&str) -> bool) -> Option<String> {
    if has(song) {
        return Some(song.to_string());
    }
    let table: &[(&str, &str)] = &[
        ("b_3_stage_a", "b_3_stage"),
        ("b_3_stage_b", "b_3_stage"),
        ("j_2_f", "s_30_stationa_lessbeat"),
        ("j_3", "s_30_stationa_lessbeat"),
        ("j_4", "s_30_stationa_lessbeat"),
        ("j_9_retake", "s_30_stationa_lessbeat"),
    ];
    for (s, b) in table {
        if *s == song && has(b) {
            return Some(b.to_string());
        }
    }
    if song.starts_with("b_4_") && has("b_4") {
        return Some("b_4".into());
    }
    None
}
