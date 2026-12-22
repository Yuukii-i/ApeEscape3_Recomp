pub mod arrange;
pub mod bank;
pub mod midi;
pub mod mix;
pub mod song;
pub mod synth;
pub mod vfi;

use std::sync::Arc;

/// Reads one song from the disc image and builds it (parse + decode). Runs on a worker thread.
pub fn load_song(vfi: &vfi::Vfi, id: &str) -> Result<Arc<song::Song>, String> {
    let has = |n: &str| vfi.find(&format!("{}{n}.hd", mix::BGM_DIR)).is_some();
    let bank = bank::bank_name(id, &has).ok_or_else(|| format!("No sound bank found for '{id}'."))?;
    let mid = vfi.read(&format!("{}{id}.mid", mix::BGM_DIR))?;
    let hd = vfi.read(&format!("{}{bank}.hd", mix::BGM_DIR))?;
    let bd = vfi.read(&format!("{}{bank}.bd", mix::BGM_DIR))?;
    Ok(Arc::new(song::Song::build(id, &bank, &mid, &hd, &bd)?))
}
