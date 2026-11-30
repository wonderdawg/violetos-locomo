//! Persistent local library index, stations list, and local MP3 track storage in /data/locomo/.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const TRACKS_DIR: &str = "/data/locomo/tracks";
pub const TMP_TRACKS_DIR: &str = "/tmp/locomo";
pub const INDEX_PATH: &str = "/data/locomo/library.json";
pub const PREFS_PATH: &str = "/data/locomo/prefs.json";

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

pub fn save_track_bytes(id: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    ensure_dirs();
    let dest = track_path(id);
    if let Err(e) = fs::write(&dest, bytes) {
        let _ = fs::remove_file(&dest);
        return Err(e);
    }
    Ok(dest)
}

/// Remove any oversized (>1.2 MiB) legacy 96k tracks so all 43 compact 24k favorites fit cleanly.
pub fn prune_oversized() -> usize {
    let mut removed = 0;
    let Ok(entries) = fs::read_dir(TRACKS_DIR) else { return 0; };
    for entry in entries.flatten() {
        if entry.metadata().is_ok_and(|m| m.len() > 1_200_000) {
            if fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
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
        let tmp = format!("{INDEX_PATH}.tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, INDEX_PATH);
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
        let tmp = format!("{PREFS_PATH}.tmp");
        if fs::write(&tmp, bytes).is_ok() {
            let _ = fs::rename(&tmp, PREFS_PATH);
        }
    }
}
