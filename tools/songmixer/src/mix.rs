//! Saved mixes (mods/music_mix/*.json), the song list and the known level names.

use crate::vfi::Vfi;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const BGM_DIR: &str = "debug/us/sound/bgm/";

pub const KNOWN_LEVELS: &[(&str, &str)] = &[
    ("s_18_156bpm", "seaside_a"),
    ("s_3_update", "castle_a"),
    ("s_31_update", "tomo_a"),
    ("b_1_white_brass", "boss1_a"),
    ("b_3_stage_a", "boss2_a"),
    ("b_3_yellow_update", "boss3_a"),
    ("j_2_f", "travel_a"),
    ("s_30_stationa_lessbeat", "Hub"),
];

pub fn known_level(song: &str) -> Option<&'static str> {
    KNOWN_LEVELS.iter().find(|(s, _)| *s == song).map(|(_, l)| *l)
}

#[derive(Clone, Debug)]
pub struct SongEntry {
    pub id: String,
}

/// Every song (.mid) in the archive: known levels first (in table order), then the rest by name.
pub fn list_songs(vfi: &Vfi) -> Vec<SongEntry> {
    let mut ids: Vec<String> = vfi
        .files
        .iter()
        .filter_map(|f| {
            let low = f.path.to_ascii_lowercase();
            let rest = low.strip_prefix(BGM_DIR)?;
            let id = rest.strip_suffix(".mid")?;
            if id.contains('/') { None } else { Some(id.to_string()) }
        })
        .collect();
    ids.sort();
    ids.dedup();
    let mut out: Vec<SongEntry> = Vec::new();
    for (s, _) in KNOWN_LEVELS {
        if let Some(p) = ids.iter().position(|i| i == s) {
            out.push(SongEntry { id: ids.remove(p) });
        }
    }
    out.extend(ids.into_iter().map(|id| SongEntry { id }));
    out
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickRange {
    #[serde(rename = "startTick")]
    pub start_tick: u64,
    #[serde(rename = "endTick")]
    pub end_tick: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PartMix {
    pub samples: Vec<u32>,
    pub low: u8,
    pub high: u8,
    pub name: String,
    pub volume: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mute: Vec<TickRange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fill: Vec<TickRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<TickRange>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ChanMix {
    pub channel: u8,
    pub name: String,
    pub volume: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartMix>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Mix {
    #[serde(rename = "fadeMs")]
    pub fade_ms: u32,
    pub channels: Vec<ChanMix>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Mixes {
    pub crouch: Mix,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MixFile {
    pub version: u32,
    pub song: String,
    #[serde(default)]
    pub level: String,
    pub mixes: Mixes,
}

/// A file name that cannot leave the folder: letters, digits, '-' and '_' only.
pub fn safe_name(level: &str, song: &str) -> String {
    fn clean(s: &str) -> String {
        let mut out = String::new();
        for c in s.trim().chars() {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                out.push(c);
            } else if !out.ends_with('_') {
                out.push('_');
            }
        }
        let t: String = out.trim_matches('_').chars().take(64).collect();
        t.trim_matches('_').to_string()
    }
    let mut n = clean(level);
    if n.is_empty() {
        n = clean(song);
    }
    if n.is_empty() {
        n = "song".into();
    }
    let low = n.to_ascii_lowercase();
    let reserved = ["con", "prn", "aux", "nul"].contains(&low.as_str())
        || ((low.starts_with("com") || low.starts_with("lpt")) && low.len() == 4 && low.as_bytes()[3].is_ascii_digit());
    if reserved {
        n.insert(0, '_');
    }
    n
}

pub fn scan(dir: &Path) -> Vec<(PathBuf, MixFile)> {
    let mut found: Vec<(SystemTime, PathBuf, MixFile)> = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("json") {
            continue;
        }
        if let Ok(txt) = fs::read_to_string(&p) {
            if let Ok(m) = serde_json::from_str::<MixFile>(&txt) {
                let mtime = fs::metadata(&p)
                    .and_then(|md| md.modified())
                    .unwrap_or(SystemTime::UNIX_EPOCH);
                found.push((mtime, p, m));
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found.into_iter().map(|(_, p, m)| (p, m)).collect()
}

pub fn find_for_song(dir: &Path, song: &str) -> Option<(PathBuf, MixFile)> {
    scan(dir).into_iter().find(|(_, m)| m.song == song)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SongGroup {
    ToMix,
    Mixed,
    Unnamed,
}

impl SongGroup {
    pub fn title(self) -> &'static str {
        match self {
            SongGroup::ToMix => "To mix",
            SongGroup::Mixed => "Mixed",
            SongGroup::Unnamed => "Unnamed",
        }
    }
}

pub fn is_mixed(file: &MixFile) -> bool {
    file.mixes.crouch.channels.iter().any(|c| {
        (c.volume.is_finite() && c.volume < 1.0 - 1e-6)
            || c.parts.iter().any(|p| {
                (p.volume.is_finite() && p.volume < 1.0 - 1e-6)
                    || !p.mute.is_empty()
                    || !p.fill.is_empty()
            })
    })
}

pub fn classify_song(song_id: &str, saved: Option<&MixFile>) -> (Option<String>, SongGroup) {
    let saved_name = saved
        .map(|f| f.level.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.to_string());
    let name = saved_name.or_else(|| known_level(song_id).map(|s| s.to_string()));
    let mixed = saved.is_some_and(is_mixed);
    let group = if mixed {
        SongGroup::Mixed
    } else if name.is_some() {
        SongGroup::ToMix
    } else {
        SongGroup::Unnamed
    };
    (name, group)
}

pub fn nat_cmp(a: &str, b: &str) -> Ordering {
    fn split_chunk(s: &str) -> (&str, bool, &str) {
        let is_num = s.as_bytes().first().is_some_and(|b| b.is_ascii_digit());
        let end = s
            .bytes()
            .position(|b| b.is_ascii_digit() != is_num)
            .unwrap_or(s.len());
        (&s[..end], is_num, &s[end..])
    }
    let (mut ra, mut rb) = (a, b);
    while !ra.is_empty() && !rb.is_empty() {
        let (ca, na, next_a) = split_chunk(ra);
        let (cb, nb, next_b) = split_chunk(rb);
        let ord = if na && nb {
            let ta = ca.trim_start_matches('0');
            let tb = cb.trim_start_matches('0');
            ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb))
        } else {
            ca.chars()
                .map(|c| c.to_ascii_lowercase())
                .cmp(cb.chars().map(|c| c.to_ascii_lowercase()))
        };
        if ord != Ordering::Equal {
            return ord;
        }
        ra = next_a;
        rb = next_b;
    }
    ra.len().cmp(&rb.len()).then_with(|| a.cmp(b))
}

pub fn cmp_song_items(a_name: Option<&str>, a_id: &str, b_name: Option<&str>, b_id: &str) -> Ordering {
    match (a_name, b_name) {
        (Some(an), Some(bn)) => nat_cmp(an, bn).then_with(|| nat_cmp(a_id, b_id)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => nat_cmp(a_id, b_id),
    }
}

/// Writes the mix atomically. `previous` = the file this song was loaded from; it is removed when the
/// level name (and so the file name) changed. Never overwrites another song's file.
pub fn save(dir: &Path, file: &MixFile, previous: Option<&Path>) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let name = safe_name(&file.level, &file.song);
    let target = dir.join(format!("{name}.json"));
    if target.parent() != Some(dir) {
        return Err("Unsafe level name.".into());
    }
    if target.exists() {
        let ok = fs::read_to_string(&target)
            .ok()
            .and_then(|t| serde_json::from_str::<MixFile>(&t).ok())
            .map(|m| m.song == file.song)
            .unwrap_or(false);
        if !ok {
            return Err(format!(
                "The file {name}.json already belongs to a different song. Not overwritten; type another level name."
            ));
        }
    }
    let mut f = file.clone();
    for c in f.mixes.crouch.channels.iter_mut() {
        if !c.volume.is_finite() {
            return Err("Invalid channel volume.".into());
        }
        c.volume = (c.volume.clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
        for p in c.parts.iter_mut() {
            if !p.volume.is_finite() {
                return Err("Invalid part volume.".into());
            }
            p.volume = (p.volume.clamp(0.0, 1.0) * 1000.0).round() / 1000.0;
        }
    }
    let text = serde_json::to_string_pretty(&f).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!("{name}.json.tmp"));
    fs::write(&tmp, text.as_bytes()).map_err(|e| format!("Cannot write {}: {e}", tmp.display()))?;
    if let Err(e) = fs::rename(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Cannot save {}: {e}", target.display()));
    }
    if let Some(prev) = previous {
        if prev != target && prev.parent() == Some(dir) {
            let same_song = fs::read_to_string(prev)
                .ok()
                .and_then(|t| serde_json::from_str::<MixFile>(&t).ok())
                .map(|m| m.song == file.song)
                .unwrap_or(false);
            if same_song {
                let _ = fs::remove_file(prev);
            }
        }
    }
    Ok(target)
}
