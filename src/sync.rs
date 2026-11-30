//! HTTPS sync client for standalone Locomo app (works on ANY Wi-Fi via Cloudflare HTTPS tunnel).
//! Syncs full library, downloads MP3s persistently to /data/locomo/tracks/<id>.mp3,
//! background-syncs all Favorites to local storage, toggles favorites two-way,
//! and triggers generation on your Mac's Locomo Music app.
use crate::library::{self, Track};
use serde_json::Value;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

const LAN_URLS: &[&str] = &[
    "http://192.168.4.34:19470",
    "http://192.168.4.35:19470",
];
const TUNNEL_URL: &str = "https://harvey-gourmet-menu-characteristic.trycloudflare.com";
const AUTH_HDR: &str = "Bearer 7ee30c29d08efed689d2694cbdfb8fd6";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkMode {
    Lan,
    #[allow(dead_code)]
    Relay,
    Offline,
}

pub enum SyncCmd {
    RefreshLibrary,
    DownloadAndPlay(String),
    SyncFavorites(Vec<String>),
    ToggleFavorite(String),
    MarkPlayed(String),
    Generate {
        station: String,
        length: Option<u32>,
        count: u32,
        overnight: bool,
    },
    Control(String),
}

pub enum SyncEvent {
    Link(LinkMode),
    LibraryUpdated(Vec<Track>),
    TrackCached { id: String, play_now: bool },
    DownloadFailed { id: String, error: String },
    SyncProgress(String),
    MacStatus(String),
    FavoriteUpdated { id: String, favorite: bool },
    #[allow(dead_code)]
    GeneratedTrack(Track),
}

pub fn spawn() -> (Sender<SyncCmd>, Receiver<SyncEvent>) {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (evt_tx, evt_rx) = mpsc::channel();
    std::thread::spawn(move || worker(cmd_rx, evt_tx));
    (cmd_tx, evt_rx)
}

static ACTIVE_BASE: std::sync::Mutex<Option<&'static str>> = std::sync::Mutex::new(None);

fn api_get(path: &str) -> Result<(u16, Vec<u8>), String> {
    if let Some(base) = ACTIVE_BASE.lock().ok().and_then(|g| *g) {
        let url = format!("{base}{path}");
        if let Ok(r) = violet::http::get(&url, &[("Authorization", AUTH_HDR)]) {
            return Ok((r.status, r.body));
        }
        if let Ok(mut g) = ACTIVE_BASE.lock() {
            *g = None;
        }
    }
    // Try direct local LAN first (zero TLS, zero internet round-trip), then Cloudflare tunnel.
    let mut last_err = String::from("unreachable");
    for &base in LAN_URLS.iter().chain(std::iter::once(&TUNNEL_URL)) {
        let url = format!("{base}{path}");
        match violet::http::get(&url, &[("Authorization", AUTH_HDR)]) {
            Ok(r) => {
                if let Ok(mut g) = ACTIVE_BASE.lock() {
                    *g = Some(base);
                }
                println!("locomo: connected via {base}");
                return Ok((r.status, r.body));
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

fn encode_param(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn worker(cmd_rx: Receiver<SyncCmd>, evt: Sender<SyncEvent>) {
    let mut online = false;
    let mut pending_fav_sync: Vec<String> = Vec::new();
    let mut fav_sync_total: usize = 0;
    let mut fav_sync_done: usize = 0;
    let mut was_generating = false;
    let mut poll_ticks: u32 = 0;

    let fetch_lib = |evt: &Sender<SyncEvent>| -> bool {
        match api_get("/v1/library") {
            Ok((200, body)) => match serde_json::from_slice::<Vec<Track>>(&body) {
                Ok(tracks) => {
                    println!("locomo: synced {} tracks from Mac over HTTPS", tracks.len());
                    library::save_index(&tracks);
                    let _ = evt.send(SyncEvent::Link(LinkMode::Lan));
                    let _ = evt.send(SyncEvent::LibraryUpdated(tracks));
                    true
                }
                Err(e) => {
                    println!("locomo: bad library json: {e}");
                    false
                }
            },
            Ok((code, _)) => {
                println!("locomo: library HTTP {code}");
                false
            }
            Err(e) => {
                println!("locomo: library err: {e}");
                false
            }
        }
    };

    // Initial sync on startup
    online = fetch_lib(&evt);
    if !online {
        let _ = evt.send(SyncEvent::Link(LinkMode::Offline));
    }

    loop {
        let timeout = if pending_fav_sync.is_empty() {
            Duration::from_millis(600)
        } else {
            Duration::from_millis(40)
        };

        match cmd_rx.recv_timeout(timeout) {
            Ok(SyncCmd::RefreshLibrary) => {
                online = fetch_lib(&evt);
                if online {
                    let _ = evt.send(SyncEvent::SyncProgress(String::new()));
                } else {
                    let _ = evt.send(SyncEvent::Link(LinkMode::Offline));
                    let _ = evt.send(SyncEvent::SyncProgress("Offline — playing saved Moto songs".into()));
                }
            }
            Ok(SyncCmd::DownloadAndPlay(id)) => {
                if library::is_local(&id) {
                    let _ = evt.send(SyncEvent::TrackCached { id, play_now: true });
                    continue;
                }
                let _ = evt.send(SyncEvent::SyncProgress("Downloading to Moto…".into()));
                match api_get(&format!("/v1/audio/{id}.mp3")) {
                    Ok((200, bytes)) if bytes.len() > 1024 => {
                        let mut saved = library::save_track_bytes(&id, &bytes);
                        if saved.is_err() {
                            let idx = library::load_index();
                            for _ in 0..3 {
                                if library::evict_non_favorite(&idx, &id).is_none() {
                                    break;
                                }
                                saved = library::save_track_bytes(&id, &bytes);
                                if saved.is_ok() {
                                    break;
                                }
                            }
                        }
                        match saved {
                            Ok(_) => {
                                println!("locomo: saved {id} ({} B) to /data/locomo/tracks", bytes.len());
                                online = true;
                                let _ = evt.send(SyncEvent::Link(LinkMode::Lan));
                                let _ = evt.send(SyncEvent::SyncProgress(String::new()));
                                let _ = evt.send(SyncEvent::TrackCached { id, play_now: true });
                            }
                            Err(e) => {
                                println!("locomo: /data save failed ({e}), streaming from /tmp");
                                if library::save_temp_track(&id, &bytes).is_ok() {
                                    online = true;
                                    let _ = evt.send(SyncEvent::Link(LinkMode::Lan));
                                    let _ = evt.send(SyncEvent::SyncProgress(String::new()));
                                    let _ = evt.send(SyncEvent::TrackCached { id, play_now: true });
                                } else {
                                    let _ = evt.send(SyncEvent::DownloadFailed {
                                        id,
                                        error: format!("Storage full: {e}"),
                                    });
                                }
                            }
                        }
                    }
                    Ok((code, _)) => {
                        let _ = evt.send(SyncEvent::DownloadFailed {
                            id,
                            error: format!("Download HTTP {code}"),
                        });
                    }
                    Err(e) => {
                        println!("locomo: download err: {e}");
                        let _ = evt.send(SyncEvent::DownloadFailed {
                            id,
                            error: "Could not reach Mac to download".into(),
                        });
                    }
                }
            }
            Ok(SyncCmd::SyncFavorites(ids)) => {
                pending_fav_sync = ids.into_iter().filter(|id| !library::is_local(id)).collect();
                fav_sync_total = pending_fav_sync.len();
                fav_sync_done = 0;
                if fav_sync_total == 0 {
                    let _ = evt.send(SyncEvent::SyncProgress("All favorites saved on Moto!".into()));
                } else {
                    let _ = evt.send(SyncEvent::SyncProgress(format!(
                        "Saving favorites 0/{fav_sync_total}…"
                    )));
                }
            }
            Ok(SyncCmd::ToggleFavorite(id)) => {
                if let Ok((200, body)) = api_get(&format!("/v1/favorite/{id}")) {
                    if let Ok(v) = serde_json::from_slice::<Value>(&body) {
                        if let Some(fav) = v["favorite"].as_bool() {
                            let _ = evt.send(SyncEvent::FavoriteUpdated { id, favorite: fav });
                        }
                    }
                }
            }
            Ok(SyncCmd::MarkPlayed(id)) => {
                let _ = api_get(&format!("/v1/played/{id}"));
            }
            Ok(SyncCmd::Generate { station, length, count, overnight }) => {
                let mut q = format!(
                    "/v1/generate?station={}&count={count}&overnight={}",
                    encode_param(&station),
                    if overnight { "1" } else { "0" }
                );
                if let Some(l) = length {
                    q.push_str(&format!("&length={l}"));
                }
                match api_get(&q) {
                    Ok((200, _)) => {
                        was_generating = true;
                        let _ = evt.send(SyncEvent::MacStatus(format!("Generating {station} on Mac…")));
                    }
                    _ => {
                        let _ = evt.send(SyncEvent::MacStatus("Could not reach Mac Locomo Music.".into()));
                    }
                }
            }
            Ok(SyncCmd::Control(action)) => {
                let _ = api_get(&format!("/v1/control?action={}", encode_param(&action)));
                let _ = evt.send(SyncEvent::MacStatus("Sent stop request to Mac.".into()));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Background favorites sync: download 1 favorite per tick so playback & scrolling stay instant
                if let Some(id) = pending_fav_sync.first().cloned() {
                    pending_fav_sync.remove(0);
                    if !library::is_local(&id) {
                        if let Ok((200, bytes)) = api_get(&format!("/v1/audio/{id}.mp3")) {
                            if bytes.len() > 1024 {
                                let mut saved = library::save_track_bytes(&id, &bytes);
                                if saved.is_err() {
                                    let idx = library::load_index();
                                    while library::evict_non_favorite(&idx, &id).is_some() {
                                        saved = library::save_track_bytes(&id, &bytes);
                                        if saved.is_ok() { break; }
                                    }
                                }
                                match saved {
                                    Ok(_) => {
                                        println!("locomo: bg-saved fav {id} ({} B)", bytes.len());
                                        fav_sync_done += 1;
                                        let _ = evt.send(SyncEvent::TrackCached { id, play_now: false });
                                    }
                                    Err(e) => {
                                        println!("locomo: bg-save failed for {id}: {e} — stopping bg sync");
                                        pending_fav_sync.clear();
                                        let _ = evt.send(SyncEvent::SyncProgress(format!(
                                            "Saved {fav_sync_done} favorites (storage error: {e})"
                                        )));
                                        continue;
                                    }
                                }
                            }
                        }
                    } else {
                        fav_sync_done += 1;
                    }
                    if pending_fav_sync.is_empty() {
                        let _ = evt.send(SyncEvent::SyncProgress(format!(
                            "Saved {fav_sync_done}/{fav_sync_total} favorites on Moto"
                        )));
                    } else {
                        let _ = evt.send(SyncEvent::SyncProgress(format!(
                            "Saving favorites {fav_sync_done}/{fav_sync_total}…"
                        )));
                    }
                }

                poll_ticks = poll_ticks.wrapping_add(1);
                if poll_ticks % 8 == 0 {
                    if online {
                        if let Ok((200, body)) = api_get("/v1/status") {
                            if let Ok(v) = serde_json::from_slice::<Value>(&body) {
                                if let Some(st) = v["status"].as_str() {
                                    let _ = evt.send(SyncEvent::MacStatus(st.to_string()));
                                }
                                let gen_now = v["generating"].as_bool().unwrap_or(false);
                                if was_generating && !gen_now {
                                    fetch_lib(&evt);
                                }
                                was_generating = gen_now;
                            }
                        }
                    } else {
                        online = fetch_lib(&evt);
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
    }
}
