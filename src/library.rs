//! Persistent local library index, stations list, and local MP3 track storage in /data/locomo/.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const TRACKS_DIR: &str = "/data/locomo/tracks";
pub const TMP_TRACKS_DIR: &str = "/tmp/locomo";
pub const INDEX_PATH: &str = "/data/locomo/library.json";
pub const PREFS_PATH: &str = "/data/locomo/prefs.json";
/// Hard cap for persistent MP3 cache in /data/locomo/tracks (fits comfortably
/// inside VioletOS's 112 MiB services/files file-bridge heap).
pub const MAX_PERSISTENT_BYTES: u64 = 80_000_000;

pub const STATIONS: [&str; 18] = [
    "Future French House",
    "Latin House",
    "House",
    "Synth-Pop",
    "Indie Pop",
    "Classic Rock",
    "Punk Rock",
    "Boom Bap",
    "Lo-Fi Hip-Hop",
    "Country Pop",
    "Cool Jazz",
    "Jazz Fusion",
    "Techno",
    "Latin Techno",
    "Indie Folk",
    "Thrash Metal",
    "Progressive Metal",
    "Cinematic Hip-Hop",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub station: String,
    pub duration_ms: u64,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub played: bool,
    #[serde(default)]
    pub remake: bool,
    #[serde(default)]
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Prefs {
    pub dark: bool,
    pub shuffle: bool,
    pub repeat: u8, // 0 = off, 1 = all, 2 = one
}

pub fn ensure_dirs() {
    let _ = fs::create_dir_all(TRACKS_DIR);
    // One-time marker: purge all legacy 32 kbps cached MP3s (regardless of song length)
    // so every track on the Moto upgrades cleanly to 256 kbps 48 kHz stereo.
    let marker = Path::new(TRACKS_DIR).join(".v256k");
    if !marker.exists() {
        if let Ok(entries) = fs::read_dir(TRACKS_DIR) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("mp3") {
                    // Only purge old <256k files (skip any 3+ MB 256k tracks just downloaded)
                    if entry.metadata().is_ok_and(|m| m.len() < 2_500_000) {
                        let _ = fs::remove_file(&path);
                    }
                }
            }
        }
        let _ = fs::write(&marker, b"256k");
    }
}

pub fn track_path(id: &str) -> PathBuf {
    let p = Path::new(TRACKS_DIR).join(format!("{id}.mp3"));
    if p.exists() {
        return p;
    }
    let tmp = Path::new(TMP_TRACKS_DIR).join(format!("{id}.mp3"));
    if tmp.exists() {
        return tmp;
    }
    p
}

pub fn save_temp_track(id: &str, bytes: &[u8]) -> std::io::Result<()> {
    // Keep only the currently streamed track in /tmp so RAM stays lean.
    let _ = fs::remove_dir_all(TMP_TRACKS_DIR);
    fs::create_dir_all(TMP_TRACKS_DIR)?;
    fs::write(Path::new(TMP_TRACKS_DIR).join(format!("{id}.mp3")), bytes)
}

pub fn is_local(id: &str) -> bool {
    fs::metadata(track_path(id)).is_ok_and(|m| m.len() > 1024)
}

pub fn scan_local_ids() -> HashSet<String> {
    let mut set = HashSet::new();
    let Ok(entries) = fs::read_dir(TRACKS_DIR) else { return set; };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("mp3")
            && entry.metadata().is_ok_and(|m| m.len() > 1024)
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                set.insert(stem.to_lowercase());
            }
        }
    }
    set
}

fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    for attempt in 0..2 {
        let res = (|| -> std::io::Result<()> {
            let mut f = File::create(path)?;
            f.write_all(bytes)?;
            let _ = f.sync_all();
            Ok(())
        })();
        match res {
            Ok(()) => return Ok(()),
            Err(e) if attempt == 0 && e.raw_os_error() == Some(5) => {
                // EIO: file bridge restarted; retry once.
                continue;
            }
            Err(e) => return Err(e),
        }
    }
    unreachable!()
}

pub fn local_tracks_bytes() -> u64 {
    let Ok(entries) = fs::read_dir(TRACKS_DIR) else { return 0; };
    entries
        .flatten()
        .filter_map(|e| e.metadata().ok().map(|m| m.len()))
        .sum()
}

pub fn save_track_bytes(id: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    ensure_dirs();
    let dest = Path::new(TRACKS_DIR).join(format!("{id}.mp3"));
    let existing = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    let current = local_tracks_bytes().saturating_sub(existing);
    if current + bytes.len() as u64 > MAX_PERSISTENT_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "persistent cache budget reached",
        ));
    }
    if let Err(e) = write_synced(&dest, bytes) {
        let _ = fs::remove_file(&dest);
        return Err(e);
    }
    Ok(dest)
}

/// Trim /data/locomo/tracks/ if it exceeds MAX_PERSISTENT_BYTES so services/files never OOMs.
pub fn prune_oversized() -> usize {
    let Ok(entries) = fs::read_dir(TRACKS_DIR) else { return 0; };
    let mut files: Vec<(PathBuf, u64)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let len = e.metadata().ok()?.len();
            Some((p, len))
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, l)| *l).sum();
    if total <= MAX_PERSISTENT_BYTES {
        return 0;
    }
    // Remove largest tracks first until safely under budget.
    files.sort_by(|a, b| b.1.cmp(&a.1));
    let mut removed = 0;
    for (p, len) in files {
        if total <= MAX_PERSISTENT_BYTES {
            break;
        }
        if fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(len);
            removed += 1;
        }
    }
    removed
}

/// Evict one non-favorite cached track to free space when /data heap is tight.
pub fn evict_non_favorite(tracks: &[Track], keep_id: &str) -> Option<String> {
    let local = scan_local_ids();
    for id in local {
        if id == keep_id {
            continue;
        }
        let is_fav = tracks.iter().any(|t| t.id == id && t.favorite);
        if !is_fav {
            if fs::remove_file(track_path(&id)).is_ok() {
                return Some(id);
            }
        }
    }
    None
}

pub fn load_index() -> Vec<Track> {
    let Ok(bytes) = fs::read(INDEX_PATH) else { return Vec::new(); };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

pub fn save_index(tracks: &[Track]) {
    ensure_dirs();
    if let Ok(bytes) = serde_json::to_vec(tracks) {
        if let Err(e) = write_synced(Path::new(INDEX_PATH), &bytes) {
            println!("locomo: save_index failed: {e}");
        }
    }
}

pub fn load_prefs() -> Prefs {
    let Ok(bytes) = fs::read(PREFS_PATH) else { return Prefs::default(); };
    serde_json::from_slice(&bytes).unwrap_or_default()
}

pub fn save_prefs(prefs: &Prefs) {
    ensure_dirs();
    if let Ok(bytes) = serde_json::to_vec(prefs) {
        let _ = write_synced(Path::new(PREFS_PATH), &bytes);
    }
}
