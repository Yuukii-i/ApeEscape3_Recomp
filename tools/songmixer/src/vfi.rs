//! Read-only access to the DATA.BIN VFI archive inside the disc image (port of tools/vfi/vfi.py).
//! Only the 129 KB index is loaded; files are read by seek + read when asked for.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub const DATA_BIN_LSN: u64 = 3576;
pub const SECTOR: u64 = 2048;
const INDEX_SIZE: usize = 63 * 2048;

#[derive(Clone, Debug)]
pub struct FileRec {
    pub path: String,
    pub iso_lsn: u64,
    pub size: u64,
}

pub struct Vfi {
    pub iso: PathBuf,
    pub files: Vec<FileRec>,
    by_path: HashMap<String, usize>,
}

fn u16le(b: &[u8], o: usize) -> Result<u16, String> {
    b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or_else(|| "VFI index truncated".to_string())
}
fn u32le(b: &[u8], o: usize) -> Result<u32, String> {
    b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])).ok_or_else(|| "VFI index truncated".to_string())
}
fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    b[..end].iter().map(|&c| c as char).collect()
}

pub fn normalize(p: &str) -> String {
    let mut s = p.trim();
    for pre in ["cdrom0:", "host0:", "cdrom:", "host:"] {
        if s.len() >= pre.len() && s[..pre.len()].eq_ignore_ascii_case(pre) {
            s = &s[pre.len()..];
            break;
        }
    }
    s.replace('\\', "/").trim_start_matches('/').to_ascii_lowercase()
}

impl Vfi {
    pub fn open(iso: &Path) -> Result<Vfi, String> {
        let mut f = File::open(iso).map_err(|e| format!("Cannot open the disc image {}: {e}", iso.display()))?;
        f.seek(SeekFrom::Start(DATA_BIN_LSN * SECTOR)).map_err(|e| e.to_string())?;
        let mut idx = vec![0u8; INDEX_SIZE];
        f.read_exact(&mut idx).map_err(|_| "The disc image is too small or is not Ape Escape 3.".to_string())?;
        if &idx[0..4] != b"VFI\0" {
            return Err("This file does not look like the Ape Escape 3 disc image (no file index found).".into());
        }
        let file_tab = u32le(&idx, 0x14)? as usize;
        let dir_tab = u32le(&idx, 0x18)? as usize;
        let dir_end = u32le(&idx, 0x1C)? as usize;
        if file_tab >= dir_tab || dir_tab >= dir_end || dir_end > INDEX_SIZE {
            return Err("The file index of the disc image is damaged.".into());
        }

        // directories: rel_off -> (parent_off, name)
        let mut dirs: HashMap<usize, (usize, String)> = HashMap::new();
        let mut pos = dir_tab;
        while pos < dir_end {
            let rec_len = u16le(&idx, pos)? as usize;
            if rec_len < 8 {
                break;
            }
            let parent = u16le(&idx, pos + 4)? as usize;
            let end = (pos + rec_len).min(idx.len());
            dirs.insert(pos - dir_tab, (parent, cstr(&idx[pos + 8..end])));
            pos += rec_len;
        }
        let dir_path = |rel: usize| -> String {
            let mut parts = Vec::new();
            let mut cur = rel;
            for _ in 0..64 {
                let Some((p, name)) = dirs.get(&cur) else { break };
                parts.push(name.clone());
                if cur == 0 {
                    break;
                }
                if *p == cur || (*p == 0 && cur >= 36) {
                    break;
                }
                cur = *p;
            }
            parts.reverse();
            parts.join("/")
        };

        let mut files = Vec::new();
        let mut by_path = HashMap::new();
        let mut pos = file_tab;
        while pos < dir_tab {
            let rec_len = u16le(&idx, pos)? as usize;
            if rec_len < 12 {
                break;
            }
            let dir_rel = u16le(&idx, pos + 2)? as usize;
            let start = u32le(&idx, pos + 4)? as u64;
            let size = u32le(&idx, pos + 8)? as u64;
            let end = (pos + rec_len).min(idx.len());
            let name = cstr(&idx[pos + 12..end]);
            let d = dir_path(dir_rel);
            let full = if d.is_empty() { name } else { format!("{d}/{name}") };
            by_path.insert(full.to_ascii_lowercase(), files.len());
            files.push(FileRec { path: full, iso_lsn: DATA_BIN_LSN + start, size });
            pos += rec_len;
        }
        Ok(Vfi { iso: iso.to_path_buf(), files, by_path })
    }

    pub fn find(&self, path: &str) -> Option<&FileRec> {
        self.by_path.get(&normalize(path)).map(|&i| &self.files[i])
    }

    /// Reads one file into memory (never writes it anywhere).
    pub fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let rec = self.find(path).ok_or_else(|| format!("'{path}' is not on the disc"))?;
        let mut f = File::open(&self.iso).map_err(|e| format!("Cannot open the disc image: {e}"))?;
        f.seek(SeekFrom::Start(rec.iso_lsn * SECTOR)).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; rec.size as usize];
        f.read_exact(&mut buf).map_err(|e| format!("Cannot read '{path}': {e}"))?;
        Ok(buf)
    }
}

/// Looks for the disc image like the other tools do.
pub fn find_iso(extra: &[PathBuf]) -> Option<PathBuf> {
    if let Ok(p) = std::env::var("PS2X_ISO") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    for p in extra {
        if p.is_file() {
            return Some(p.clone());
        }
    }
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(c) = std::env::current_dir() {
        roots.push(c);
    }
    if let Ok(e) = std::env::current_exe() {
        if let Some(p) = e.parent() {
            roots.push(p.to_path_buf());
        }
    }
    for r in roots {
        let mut cur: Option<&Path> = Some(&r);
        while let Some(d) = cur {
            for rel in ["build/PS2Recomp/ps2xRuntime/ApeEscape3.iso", "ApeEscape3.iso"] {
                let c = d.join(rel);
                if c.is_file() {
                    return Some(c);
                }
            }
            cur = d.parent();
        }
    }
    None
}

/// The folder of the repository (the one that holds tools/songmixer), if we can find it.
pub fn find_repo_root() -> Option<PathBuf> {
    let mut starts: Vec<PathBuf> = Vec::new();
    if let Ok(e) = std::env::current_exe() {
        starts.push(e);
    }
    if let Ok(c) = std::env::current_dir() {
        starts.push(c);
    }
    for s in starts {
        let mut cur: Option<&Path> = s.parent();
        while let Some(d) = cur {
            if d.join("tools").join("songmixer").join("Cargo.toml").is_file() {
                return Some(d.to_path_buf());
            }
            cur = d.parent();
        }
    }
    None
}
