//! World-class Locomo Music UI for VioletOS (720x1600):
//! Faithfully modeled after Mac & iPad Locomo Music:
//! - Acid Yellow Light (#cde50b / #191919) & Ink Dark (#191919 / #cde50b)
//! - Crisp 144x144 native & bilinear-scaled real Mac station illustrations + Locomo mascot
//! - Inverted active Station cards & full-inverted playing track rows (.song-row[aria-current=true])
//! - Full-screen .now-playing-card with 264x264 artwork, locomo-orbit animation & 16-band spectrum
//! - Tactile Mac .song-length-dial rotary knob in Mac Generate Studio
use crate::{
    artwork,
    library::{Track, STATIONS},
    player::BANDS,
    style::{self, fmt_time, Theme},
    sync::LinkMode,
};
use std::collections::HashSet;
use violet::{canvas::mix, keyboard::Keyboard, Canvas, Fonts, Rect, H, W};

pub const NAV_TOP: i32 = 1484;
pub const MINI_TOP: i32 = 1364;
pub const CONTENT_TOP: i32 = 160;

// Top header buttons (safely below VioletOS's 72px trusted notch bar)
pub const HOME_BTN: Rect = Rect::new(24, 80, 138, 146);
pub const THEME_BTN: Rect = Rect::new(560, 80, 624, 146);
pub const SEARCH_BTN: Rect = Rect::new(634, 80, 696, 146);

pub const NAV_TABS: [Rect; 3] = [
    Rect::new(24, 1498, 240, 1578),
    Rect::new(252, 1498, 468, 1578),
    Rect::new(480, 1498, 696, 1578),
];

// Playlist sticky action buttons
pub const PL_PLAY_BTN: Rect = Rect::new(24, 172, 224, 236);
pub const PL_SHUFFLE_BTN: Rect = Rect::new(238, 172, 444, 236);
pub const PL_ACTION_BTN: Rect = Rect::new(458, 172, 696, 236);
pub const PL_LIST_TOP: i32 = 250;
pub const PL_ROW_H: i32 = 112;

// Search bar inside playlist
pub const SEARCH_BAR: Rect = Rect::new(24, 172, 520, 236);
pub const SEARCH_DONE: Rect = Rect::new(534, 172, 696, 236);

// Mini-player hit targets
pub const MINI_BAR: Rect = Rect::new(16, MINI_TOP, 704, MINI_TOP + 108);
pub const MINI_HEART: Rect = Rect::new(492, MINI_TOP + 14, 556, MINI_TOP + 94);
pub const MINI_PLAY: Rect = Rect::new(562, MINI_TOP + 14, 628, MINI_TOP + 94);
pub const MINI_NEXT: Rect = Rect::new(634, MINI_TOP + 14, 698, MINI_TOP + 94);

// Now Playing controls
pub const NP_COLLAPSE: Rect = Rect::new(24, 80, 146, 146);
pub const NP_HEART: Rect = Rect::new(604, 808, 688, 892);
pub const NP_SHUFFLE: Rect = Rect::new(36, 1074, 136, 1174);
pub const NP_PREV: Rect = Rect::new(152, 1066, 266, 1182);
pub const NP_PLAY: Rect = Rect::new(284, 1048, 436, 1200);
pub const NP_NEXT: Rect = Rect::new(454, 1066, 568, 1182);
pub const NP_REPEAT: Rect = Rect::new(584, 1074, 684, 1174);
pub const NP_VOL_MINUS: Rect = Rect::new(36, 1270, 112, 1342);
pub const NP_VOL_BAR: Rect = Rect::new(126, 1278, 594, 1334);
pub const NP_VOL_PLUS: Rect = Rect::new(608, 1270, 684, 1342);

// Generate Studio controls
pub const GEN_MODES: [Rect; 3] = [
    Rect::new(24, 218, 240, 292),
    Rect::new(252, 218, 468, 292),
    Rect::new(480, 218, 696, 292),
];
pub const GEN_STATION: Rect = Rect::new(24, 344, 696, 444);
// Rotary song-length dial card (tap anywhere on dial card to cycle or open picker)
pub const GEN_LENGTH: Rect = Rect::new(24, 494, 696, 704);
pub const GEN_COUNT: [Rect; 4] = [
    Rect::new(24, 756, 152, 834),
    Rect::new(164, 756, 268, 834),
    Rect::new(452, 756, 556, 834),
    Rect::new(568, 756, 696, 834),
];
pub const GEN_SUBMIT: Rect = Rect::new(24, 876, 696, 974);
pub const GEN_STOP: Rect = Rect::new(24, 992, 696, 1070);

pub const LENGTHS: [Option<u32>; 12] = [
    None,
    Some(0),
    Some(60),
    Some(90),
    Some(120),
    Some(150),
    Some(180),
    Some(240),
    Some(300),
    Some(360),
    Some(480),
    Some(600),
];

pub fn length_label(length: Option<u32>) -> String {
    match length {
        None => "Mac".into(),
        Some(0) => "Auto".into(),
        Some(s) if s % 60 == 0 => format!("{}m", s / 60),
        Some(s) => format!("{}.5m", s / 60),
    }
}

pub fn length_long_label(length: Option<u32>) -> String {
    match length {
        None => "Mac default".into(),
        Some(0) => "Auto length".into(),
        Some(s) if s % 60 == 0 => format!("{} min", s / 60),
        Some(s) => format!("{}.5 min", s / 60),
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum View {
    Stations,
    Playlist(PlaylistKind),
    Generate,
    NowPlaying,
}

#[derive(Clone, PartialEq, Eq)]
pub enum PlaylistKind {
    Favorites,
    AllSongs,
    Station(usize),
}

impl PlaylistKind {
    pub fn title(&self) -> &str {
        match self {
            Self::Favorites => "Favorites",
            Self::AllSongs => "All Songs",
            Self::Station(i) => STATIONS.get(*i).copied().unwrap_or("Station"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Picker {
    Station,
    Length,
}

pub struct UiState<'a> {
    pub view: &'a View,
    pub theme: Theme,
    pub tracks: &'a [Track],
    pub local_ids: &'a HashSet<String>,
    pub filtered: &'a [usize],
    pub scroll: f32,
    pub max_scroll: f32,
    pub link: &'a LinkMode,
    pub sync_msg: &'a str,
    pub mac_status: &'a str,
    pub current_track: Option<&'a Track>,
    pub downloading_id: Option<&'a str>,
    pub is_playing: bool,
    pub pos_ms: u64,
    pub bands: [f32; BANDS],
    pub vinyl_angle: f32,
    #[allow(dead_code)]
    pub eq_phase: u32,
    pub shuffle: bool,
    pub repeat: u8,
    pub volume: u32,
    pub search_active: bool,
    pub query: &'a str,
    pub keyboard: Option<&'a Keyboard>,
    // Generate state
    pub gen_mode: usize,
    pub gen_station: usize,
    pub gen_length: usize,
    pub gen_count: u32,
    pub gen_picker: Option<Picker>,
    pub picker_scroll: f32,
}

pub fn has_mini_player(s: &UiState) -> bool {
    *s.view != View::NowPlaying
        && s.keyboard.is_none()
        && (s.current_track.is_some() || s.downloading_id.is_some())
}

pub fn list_bottom(has_mini: bool, has_kb: bool) -> i32 {
    if has_kb {
        980
    } else if has_mini {
        MINI_TOP - 10
    } else {
        NAV_TOP - 8
    }
}

/// Geometry of Stations grid content (in virtual scroll coordinates starting at y=0).
pub const FAV_HERO_Y: i32 = 14;
pub const FAV_HERO_H: i32 = 204;
pub const ALL_ROW_Y: i32 = 232;
pub const ALL_ROW_H: i32 = 80;
pub const GRID_TOP_Y: i32 = 368;
pub const CARD_W: i32 = 326;
pub const CARD_H: i32 = 252;
pub const CARD_GAP: i32 = 20;

pub fn stations_content_height() -> i32 {
    let rows = (STATIONS.len() + 1) / 2;
    GRID_TOP_Y + (rows as i32) * (CARD_H + CARD_GAP) + 32
}

pub fn station_card_rect(index: usize, scroll: i32) -> Rect {
    let col = (index % 2) as i32;
    let row = (index / 2) as i32;
    let x0 = 24 + col * (CARD_W + CARD_GAP);
    let y0 = CONTENT_TOP + GRID_TOP_Y + row * (CARD_H + CARD_GAP) - scroll;
    Rect::new(x0, y0, x0 + CARD_W, y0 + CARD_H)
}

pub fn fav_hero_rect(scroll: i32) -> Rect {
    let y0 = CONTENT_TOP + FAV_HERO_Y - scroll;
    Rect::new(24, y0, 696, y0 + FAV_HERO_H)
}

pub fn fav_hero_play_rect(scroll: i32) -> Rect {
    let r = fav_hero_rect(scroll);
    Rect::new(r.x1 - 166, r.y0 + 132, r.x1 - 22, r.y1 - 18)
}

pub fn fav_hero_sync_rect(scroll: i32) -> Rect {
    let r = fav_hero_rect(scroll);
    Rect::new(r.x1 - 318, r.y0 + 132, r.x1 - 178, r.y1 - 18)
}

pub fn all_songs_rect(scroll: i32) -> Rect {
    let y0 = CONTENT_TOP + ALL_ROW_Y - scroll;
    Rect::new(24, y0, 696, y0 + ALL_ROW_H)
}

pub fn playlist_row_rect(idx: usize, scroll: i32) -> Rect {
    let y0 = PL_LIST_TOP + (idx as i32) * PL_ROW_H - scroll;
    Rect::new(24, y0, 696, y0 + PL_ROW_H - 8)
}

pub fn playlist_heart_rect(row: Rect) -> Rect {
    Rect::new(row.x1 - 82, row.y0 + 10, row.x1 - 4, row.y1 - 10)
}

fn center_y(r: Rect, face: &violet::Face) -> i32 {
    (r.y0 + r.y1 + face.ascent() + face.descent()) / 2
}

pub fn draw(c: &mut Canvas, f: &Fonts, s: &UiState) {
    let t = &s.theme;
    c.reset_clip();
    c.fill(c.bounds(), t.surface);

    match s.view {
        View::Stations => draw_stations(c, f, s),
        View::Playlist(kind) => draw_playlist(c, f, s, kind),
        View::Generate => draw_generate(c, f, s),
        View::NowPlaying => {
            draw_now_playing(c, f, s);
            return;
        }
    }

    if has_mini_player(s) {
        draw_mini_player(c, f, s);
    }
    if let Some(kb) = s.keyboard {
        kb.draw(c, f);
    } else {
        draw_nav(c, f, s);
    }
}

fn draw_header(
    c: &mut Canvas,
    f: &Fonts,
    s: &UiState,
    left_label: &str,
    title: &str,
    show_mascot: bool,
    show_search: bool,
) {
    let t = &s.theme;
    c.fill(Rect::new(0, 0, W as i32, CONTENT_TOP), t.surface);
    style::outline(c, HOME_BTN, 20.0, t.border, t.card);
    let lf = f.medium(22.0);
    lf.centered(c, left_label, HOME_BTN.x0, HOME_BTN.x1, center_y(HOME_BTN, &lf), t.ink);

    let title_x = if show_mascot {
        artwork::draw_art_sized(c, artwork::ART_CHARACTER, 152, 86, 38, t.ink);
        198
    } else {
        156
    };
    let tf = f.bold(34.0);
    let max_w = (if show_search { 548 } else { 616 }) - title_x;
    tf.draw(c, &tf.fit(title, max_w), title_x, 117, t.ink);

    // Subtle link dot + live status
    let (dot_col, link_txt) = match s.link {
        LinkMode::Lan => (t.ok, "Mac Sync"),
        LinkMode::Relay => (t.ink, "Mac Relay"),
        LinkMode::Offline => (t.muted, "Offline"),
    };
    c.circle((title_x + 6) as f32, 141.0, 5.0, dot_col);
    let sf = f.regular(18.0);
    let sub = if !s.sync_msg.is_empty() { s.sync_msg } else { link_txt };
    sf.draw(c, &sf.fit(sub, max_w - 18), title_x + 18, 147, t.muted);

    // Theme toggle button
    style::outline(c, THEME_BTN, 18.0, t.border, t.card);
    style::theme_icon(
        c,
        (THEME_BTN.x0 + THEME_BTN.x1) as f32 * 0.5,
        (THEME_BTN.y0 + THEME_BTN.y1) as f32 * 0.5,
        t.dark,
        t.ink,
        t.card,
    );

    if show_search {
        style::outline(c, SEARCH_BTN, 18.0, t.border, t.card);
        style::search_icon(
            c,
            (SEARCH_BTN.x0 + SEARCH_BTN.x1) as f32 * 0.5,
            (SEARCH_BTN.y0 + SEARCH_BTN.y1) as f32 * 0.5,
            t.ink,
        );
    }
    c.fill(Rect::new(24, CONTENT_TOP - 2, W as i32 - 24, CONTENT_TOP), t.line);
}

fn draw_scrollbar(c: &mut Canvas, top: i32, bottom: i32, scroll: f32, max_scroll: f32, t: &Theme) {
    if max_scroll <= 1.0 {
        return;
    }
    let track_h = (bottom - top - 24).max(40) as f32;
    let thumb_h = (track_h * (track_h / (track_h + max_scroll))).clamp(44.0, track_h * 0.55);
    let frac = (scroll / max_scroll).clamp(0.0, 1.0);
    let y0 = top + 12 + (frac * (track_h - thumb_h)) as i32;
    c.round_rect(Rect::new(W as i32 - 11, y0, W as i32 - 5, y0 + thumb_h as i32), 3.0, t.border);
}

fn draw_stations(c: &mut Canvas, f: &Fonts, s: &UiState) {
    let t = &s.theme;
    let bottom = list_bottom(has_mini_player(s), false);
    let sc = s.scroll.round() as i32;

    c.set_clip(Rect::new(0, CONTENT_TOP, W as i32, bottom));

    // 1. Featured Favorites Hero Card (bold inverted card with large 144x144 real headphones-heart art!)
    let hero = fav_hero_rect(sc);
    if hero.y1 > CONTENT_TOP && hero.y0 < bottom {
        c.round_rect(hero, 24.0, t.active_bg);
        artwork::draw_art(c, artwork::ART_FAVORITES, hero.x0 + 20, hero.y0 + 30, t.active_fg);

        let text_x = hero.x0 + 184;
        f.bold(38.0).draw(c, "Favorites", text_x, hero.y0 + 66, t.active_fg);

        let fav_total = s.tracks.iter().filter(|tr| tr.favorite).count();
        let fav_local = s.tracks.iter().filter(|tr| tr.favorite && s.local_ids.contains(&tr.id)).count();
        let sub = if fav_total == 0 {
            "Connecting to your Mac…".to_string()
        } else if fav_local == fav_total {
            format!("{fav_total} songs · All on Moto")
        } else {
            format!("{fav_total} songs · {fav_local} on Moto")
        };
        let inv_muted = mix(t.active_fg, t.active_bg, 0.25);
        f.regular(22.0).draw(c, &sub, text_x, hero.y0 + 100, inv_muted);

        // Sleek progress hairline while syncing favorites
        if fav_total > 0 && fav_local < fav_total {
            let bar = Rect::new(text_x, hero.y0 + 114, hero.x1 - 24, hero.y0 + 120);
            c.round_rect(bar, 3.0, mix(t.active_fg, t.active_bg, 0.72));
            let frac = (fav_local as f32 / fav_total as f32).clamp(0.0, 1.0);
            let fw = (bar.width() as f32 * frac) as i32;
            if fw > 4 {
                c.round_rect(Rect::new(bar.x0, bar.y0, bar.x0 + fw, bar.y1), 3.0, t.active_fg);
            }
        }

        if fav_total > fav_local {
            let sr = fav_hero_sync_rect(sc);
            style::outline(c, sr, 18.0, t.active_fg, t.active_bg);
            let sf = f.medium(21.0);
            sf.centered(c, "Save All", sr.x0, sr.x1, center_y(sr, &sf), t.active_fg);
        }

        // Play pill (centered triangle + label)
        let pr = fav_hero_play_rect(sc);
        c.round_rect(pr, 18.0, t.active_fg);
        let pf = f.bold(23.0);
        let pw = pf.width("Play");
        let group_w = 20 + 8 + pw;
        let gx = pr.x0 + (pr.width() - group_w) / 2;
        style::play_icon(c, (gx + 9) as f32, (pr.y0 + pr.y1) as f32 * 0.5, 9.5, t.active_bg);
        pf.draw(c, "Play", gx + 28, center_y(pr, &pf), t.active_bg);
    }

    // 2. All Songs quick row
    let all_r = all_songs_rect(sc);
    if all_r.y1 > CONTENT_TOP && all_r.y0 < bottom {
        style::outline(c, all_r, 20.0, t.border, t.card);
        let af = f.bold(26.0);
        af.draw(c, "All Songs", all_r.x0 + 26, center_y(all_r, &af), t.ink);
        let total = s.tracks.len();
        let local = s.local_ids.len();
        let meta = format!("{total} tracks · {local} on Moto  ›");
        let mf = f.regular(21.0);
        mf.draw(c, &meta, all_r.x1 - 24 - mf.width(&meta), center_y(all_r, &mf), t.muted);
    }

    // Section heading
    let sec_y = CONTENT_TOP + GRID_TOP_Y - 16 - sc;
    if sec_y > CONTENT_TOP - 30 && sec_y < bottom + 30 {
        f.bold(22.0).draw(c, "STATIONS", 26, sec_y, t.muted);
    }

    // 3. 2-Column Station Cards Grid (.category-card with LARGE centered 144x144 artwork!)
    for (i, &name) in STATIONS.iter().enumerate() {
        let r = station_card_rect(i, sc);
        if r.y1 < CONTENT_TOP || r.y0 > bottom {
            continue;
        }
        let is_playing_here = s.is_playing && s.current_track.is_some_and(|ct| ct.station == name);
        let (card_fg, card_sub) = if is_playing_here {
            c.round_rect(r, 22.0, t.active_bg);
            (t.active_fg, mix(t.active_fg, t.active_bg, 0.28))
        } else {
            style::outline(c, r, 22.0, t.border, t.card);
            (t.ink, t.muted)
        };

        // Center the crisp 144x144 native Mac Locomo illustration boldly in the upper card!
        let art_x = r.x0 + (r.width() - artwork::ART_SIZE as i32) / 2;
        artwork::draw_art(c, i, art_x, r.y0 + 18, card_fg);

        let count = s.tracks.iter().filter(|tr| tr.station == name).count();
        let unplayed = s.tracks.iter().filter(|tr| tr.station == name && !tr.played).count();

        if is_playing_here {
            style::locomo_orbit(
                c,
                (r.x1 - 30) as f32,
                (r.y0 + 30) as f32,
                14.0,
                s.vinyl_angle,
                t.active_fg,
                mix(t.active_fg, t.active_bg, 0.65),
            );
        } else if unplayed > 0 {
            let badge = Rect::new(r.x1 - 76, r.y0 + 14, r.x1 - 14, r.y0 + 44);
            c.round_rect(badge, 14.0, t.active_bg);
            let bf = f.bold(16.0);
            bf.centered(c, "NEW", badge.x0, badge.x1, center_y(badge, &bf), t.active_fg);
        }

        let nf = f.bold(24.0);
        nf.draw(c, &nf.fit(name, r.width() - 36), r.x0 + 20, r.y1 - 46, card_fg);
        let cf = f.regular(19.0);
        let sub = if count == 1 { "1 song".to_string() } else { format!("{count} songs") };
        cf.draw(c, &sub, r.x0 + 20, r.y1 - 18, card_sub);
    }

    draw_scrollbar(c, CONTENT_TOP, bottom, s.scroll, s.max_scroll, t);
    c.reset_clip();

    draw_header(c, f, s, "‹ Home", "Locomo", true, true);
}

fn draw_playlist(c: &mut Canvas, f: &Fonts, s: &UiState, kind: &PlaylistKind) {
    let t = &s.theme;
    let bottom = list_bottom(has_mini_player(s), s.keyboard.is_some());
    let sc = s.scroll.round() as i32;

    c.set_clip(Rect::new(0, PL_LIST_TOP, W as i32, bottom));

    if s.filtered.is_empty() {
        artwork::draw_art_sized(c, artwork::ART_CHARACTER, (W as i32 - 192) / 2, PL_LIST_TOP + 84, 192, t.ink);
        if s.tracks.is_empty() {
            style::locomo_orbit(c, W as f32 * 0.5, (PL_LIST_TOP + 320) as f32, 20.0, s.vinyl_angle, t.ink, t.border);
        }
        let msg = if s.tracks.is_empty() {
            "Syncing library from your Mac…"
        } else if !s.query.is_empty() {
            "No matching songs."
        } else {
            "No songs here yet. Tap + Generate!"
        };
        f.regular(25.0).centered(c, msg, 36, W as i32 - 36, PL_LIST_TOP + 378, t.muted);
    } else {
        let first = ((sc - 20).max(0) / PL_ROW_H) as usize;
        let visible = ((bottom - PL_LIST_TOP) / PL_ROW_H + 3) as usize;
        let end = (first + visible).min(s.filtered.len());

        for idx in first..end {
            let ti = s.filtered[idx];
            let tr = &s.tracks[ti];
            let r = playlist_row_rect(idx, sc);
            if r.y1 < PL_LIST_TOP || r.y0 > bottom {
                continue;
            }
            let is_active = s.current_track.is_some_and(|ct| ct.id == tr.id);
            let is_dl = s.downloading_id == Some(tr.id.as_str());
            let is_cached = s.local_ids.contains(&tr.id);

            // Authentic Mac Locomo `.song-row[aria-current=true]`: FULL INVERTED SOLID ROW!
            let (row_bg, row_fg, row_sub) = if is_active {
                c.round_rect(r, 18.0, t.active_bg);
                (t.active_bg, t.active_fg, mix(t.active_fg, t.active_bg, 0.30))
            } else {
                c.fill(Rect::new(r.x0 + 10, r.y1 + 3, r.x1 - 10, r.y1 + 5), t.line);
                (t.surface, t.ink, if is_dl { t.ink } else { t.muted })
            };

            // Left play/eq indicator
            let icx = r.x0 + 38;
            let icy = (r.y0 + r.y1) / 2;
            if is_active {
                style::eq_bars(c, icx, icy, s.vinyl_angle * 2.2, s.is_playing, row_fg);
            } else {
                c.ring(icx as f32, icy as f32, 22.0, 2.0, t.border);
                style::play_icon(c, (icx + 2) as f32, icy as f32, 9.0, t.ink);
                if !tr.played {
                    c.circle((r.x0 + 8) as f32, icy as f32, 4.5, t.ink);
                }
            }

            // Title & optional Remake tag
            let title_x = r.x0 + 78;
            let title_w = r.width() - 170;
            let tf = if is_active { f.bold(26.0) } else { f.medium(26.0) };
            let title_fit = tf.fit(&tr.title, if tr.remake { title_w - 92 } else { title_w });
            let end_x = tf.draw(c, &title_fit, title_x, r.y0 + 42, row_fg);
            if tr.remake {
                let tag = Rect::new(end_x + 10, r.y0 + 18, end_x + 92, r.y0 + 44);
                style::outline(c, tag, 12.0, row_sub, row_bg);
                let rf = f.bold(14.0);
                rf.centered(c, "REMAKE", tag.x0, tag.x1, center_y(tag, &rf), row_sub);
            }

            let dur = fmt_time(tr.duration_ms);
            let status_tag = if is_dl {
                "Downloading…"
            } else if is_cached {
                "On Moto"
            } else {
                "Mac"
            };
            let sub = match kind {
                PlaylistKind::Station(_) => format!("{dur}  ·  {status_tag}"),
                _ => format!("{}  ·  {dur}  ·  {status_tag}", tr.station),
            };
            let sf = f.regular(20.0);
            sf.draw(c, &sf.fit(&sub, title_w), title_x, r.y0 + 78, row_sub);

            // Heart button
            let hr = playlist_heart_rect(r);
            style::heart(
                c,
                (hr.x0 + hr.x1) as f32 * 0.5,
                (hr.y0 + hr.y1) as f32 * 0.5,
                14.0,
                tr.favorite,
                if tr.favorite { row_fg } else if is_active { row_sub } else { t.border },
                row_bg,
            );
        }
    }

    draw_scrollbar(c, PL_LIST_TOP, bottom, s.scroll, s.max_scroll, t);
    c.reset_clip();

    // Sticky top action bar
    c.fill(Rect::new(0, CONTENT_TOP, W as i32, PL_LIST_TOP), t.surface);
    if s.search_active {
        style::outline(c, SEARCH_BAR, 18.0, t.ink, t.card);
        let q = if s.query.is_empty() { "Type to filter songs…" } else { s.query };
        let qf = f.medium(24.0);
        qf.draw(
            c,
            &qf.fit(q, SEARCH_BAR.width() - 32),
            SEARCH_BAR.x0 + 18,
            center_y(SEARCH_BAR, &qf),
            if s.query.is_empty() { t.muted } else { t.ink },
        );
        c.round_rect(SEARCH_DONE, 18.0, t.active_bg);
        let df = f.bold(23.0);
        df.centered(c, "Done", SEARCH_DONE.x0, SEARCH_DONE.x1, center_y(SEARCH_DONE, &df), t.active_fg);
    } else {
        c.round_rect(PL_PLAY_BTN, 20.0, t.active_bg);
        let pf = f.bold(23.0);
        let group_w = 20 + 10 + pf.width("Play");
        let gx = PL_PLAY_BTN.x0 + (PL_PLAY_BTN.width() - group_w) / 2;
        style::play_icon(c, (gx + 9) as f32, (PL_PLAY_BTN.y0 + PL_PLAY_BTN.y1) as f32 * 0.5, 10.0, t.active_fg);
        pf.draw(c, "Play", gx + 30, center_y(PL_PLAY_BTN, &pf), t.active_fg);

        style::pill(c, PL_SHUFFLE_BTN, 20.0, s.shuffle, t);
        let shf = f.bold(22.0);
        shf.centered(
            c,
            if s.shuffle { "Shuffle On" } else { "Shuffle" },
            PL_SHUFFLE_BTN.x0,
            PL_SHUFFLE_BTN.x1,
            center_y(PL_SHUFFLE_BTN, &shf),
            if s.shuffle { t.active_fg } else { t.ink },
        );

        let right_label = match kind {
            PlaylistKind::Favorites => "Save All",
            PlaylistKind::Station(_) => "+ Generate",
            PlaylistKind::AllSongs => "Refresh",
        };
        style::outline(c, PL_ACTION_BTN, 20.0, t.border, t.card);
        let rf = f.bold(22.0);
        rf.centered(c, right_label, PL_ACTION_BTN.x0, PL_ACTION_BTN.x1, center_y(PL_ACTION_BTN, &rf), t.ink);
    }
    c.fill(Rect::new(24, PL_LIST_TOP - 2, W as i32 - 24, PL_LIST_TOP), t.line);

    let title = format!("{} ({})", kind.title(), s.filtered.len());
    draw_header(c, f, s, "‹ Back", &title, false, true);
}

fn draw_generate(c: &mut Canvas, f: &Fonts, s: &UiState) {
    let t = &s.theme;
    let bottom = list_bottom(has_mini_player(s), false);

    if let Some(picker) = s.gen_picker {
        let sc = s.picker_scroll.round() as i32;
        c.set_clip(Rect::new(0, CONTENT_TOP, W as i32, bottom));
        let count = if picker == Picker::Station { STATIONS.len() } else { LENGTHS.len() };
        for i in 0..count {
            let y0 = CONTENT_TOP + 16 + (i as i32) * 98 - sc;
            let r = Rect::new(24, y0, 696, y0 + 86);
            if r.y1 < CONTENT_TOP || r.y0 > bottom {
                continue;
            }
            let selected = if picker == Picker::Station { s.gen_station == i } else { s.gen_length == i };
            let label = if picker == Picker::Station {
                STATIONS[i].to_string()
            } else {
                length_long_label(LENGTHS[i])
            };
            style::pill(c, r, 18.0, selected, t);
            let fg = if selected { t.active_fg } else { t.ink };
            let text_x = if picker == Picker::Station {
                artwork::draw_art_sized(c, i, r.x0 + 16, r.y0 + 13, 60, fg);
                r.x0 + 92
            } else {
                r.x0 + 26
            };
            let lf = f.medium(26.0);
            lf.draw(c, &label, text_x, center_y(r, &lf), fg);
        }
        draw_scrollbar(c, CONTENT_TOP, bottom, s.picker_scroll, s.max_scroll, t);
        c.reset_clip();
        let hdr = if picker == Picker::Station { "Choose Station" } else { "Song Length" };
        draw_header(c, f, s, "‹ Back", hdr, false, false);
        return;
    }

    f.regular(22.0).draw(c, "Creates new tracks on your Mac & syncs to Moto.", 26, 196, t.muted);

    for (i, title) in ["One Song", "Continuous", "Overnight"].iter().enumerate() {
        style::pill(c, GEN_MODES[i], 18.0, s.gen_mode == i, t);
        let mf = f.bold(22.0);
        mf.centered(
            c,
            title,
            GEN_MODES[i].x0,
            GEN_MODES[i].x1,
            center_y(GEN_MODES[i], &mf),
            if s.gen_mode == i { t.active_fg } else { t.ink },
        );
    }

    if s.gen_mode == 2 {
        let info = Rect::new(24, 344, 696, 560);
        style::outline(c, info, 22.0, t.border, t.card);
        artwork::draw_art_sized(c, artwork::ART_CHARACTER, info.x0 + 24, info.y0 + 44, 124, t.ink);
        f.bold(28.0).draw(c, "Overnight Batch", info.x0 + 170, info.y0 + 76, t.ink);
        f.regular(22.0).draw(c, "Creates 5 new songs per station", info.x0 + 170, info.y0 + 116, t.muted);
        f.regular(22.0).draw(c, "while your Mac is idle & plugged in.", info.x0 + 170, info.y0 + 148, t.muted);
    } else {
        f.bold(19.0).draw(c, "STATION", 28, 332, t.muted);
        style::outline(c, GEN_STATION, 20.0, t.border, t.card);
        artwork::draw_art_sized(c, s.gen_station, GEN_STATION.x0 + 16, GEN_STATION.y0 + 14, 72, t.ink);
        let gf = f.bold(27.0);
        gf.draw(c, STATIONS[s.gen_station], GEN_STATION.x0 + 104, center_y(GEN_STATION, &gf), t.ink);
        gf.draw(c, "›", GEN_STATION.x1 - 36, center_y(GEN_STATION, &gf), t.muted);

        // Authentic Mac Locomo `.song-length-dial` card!
        f.bold(19.0).draw(c, "SONG LENGTH", 28, 482, t.muted);
        style::outline(c, GEN_LENGTH, 22.0, t.border, t.card);
        let dial_cx = (GEN_LENGTH.x0 + 132) as f32;
        let dial_cy = (GEN_LENGTH.y0 + GEN_LENGTH.y1) as f32 * 0.5;
        let short_lbl = length_label(LENGTHS[s.gen_length]);
        style::draw_length_dial(c, f, dial_cx, dial_cy, 62.0, s.gen_length, LENGTHS.len(), &short_lbl, t);
        f.bold(28.0).draw(c, &length_long_label(LENGTHS[s.gen_length]), GEN_LENGTH.x0 + 256, GEN_LENGTH.y0 + 96, t.ink);
        f.regular(21.0).draw(c, "Tap to choose length  ›", GEN_LENGTH.x0 + 256, GEN_LENGTH.y0 + 132, t.muted);

        if s.gen_mode == 1 {
            f.bold(19.0).draw(c, "AUTOMATIC SONGS", 28, 742, t.muted);
            let cf = f.bold(23.0);
            for (i, lbl) in ["−10", "−1", "+1", "+10"].iter().enumerate() {
                style::outline(c, GEN_COUNT[i], 18.0, t.border, t.card);
                cf.centered(c, lbl, GEN_COUNT[i].x0, GEN_COUNT[i].x1, center_y(GEN_COUNT[i], &cf), t.ink);
            }
            let nf = f.bold(38.0);
            nf.centered(c, &s.gen_count.to_string(), 274, 446, center_y(GEN_COUNT[0], &nf), t.ink);
        }
    }

    let submit_label = match s.gen_mode {
        0 => "Make a Song on Mac",
        1 => "Start Continuous Generation",
        _ => "Arm Overnight Batch",
    };
    c.round_rect(GEN_SUBMIT, 24.0, t.active_bg);
    let subf = f.bold(27.0);
    subf.centered(c, submit_label, GEN_SUBMIT.x0, GEN_SUBMIT.x1, center_y(GEN_SUBMIT, &subf), t.active_fg);

    if s.gen_mode != 0 {
        style::outline(c, GEN_STOP, 20.0, t.danger, t.surface);
        let stop_lbl = if s.gen_mode == 1 { "Stop Generation on Mac" } else { "Disarm Overnight Batch" };
        let stf = f.bold(23.0);
        stf.centered(c, stop_lbl, GEN_STOP.x0, GEN_STOP.x1, center_y(GEN_STOP, &stf), t.danger);
    }

    // Live Mac status card with orbiting Locomo indicator
    let st_box = Rect::new(24, 1094, 696, 1228);
    style::outline(c, st_box, 20.0, t.line, t.card);
    f.bold(19.0).draw(c, "MAC STUDIO STATUS", st_box.x0 + 24, st_box.y0 + 38, t.muted);
    let msg = if s.mac_status.is_empty() {
        "Ready — your Mac's Locomo Music is standing by."
    } else {
        s.mac_status
    };
    let is_busy = s.mac_status.to_lowercase().contains("generat");
    if is_busy {
        style::locomo_orbit(c, (st_box.x1 - 42) as f32, (st_box.y0 + 42) as f32, 14.0, s.vinyl_angle, t.ink, t.border);
    }
    let mf = f.regular(22.0);
    mf.draw(c, &mf.fit(msg, st_box.width() - 88), st_box.x0 + 24, st_box.y0 + 84, t.ink);

    draw_header(c, f, s, "‹ Home", "Mac Studio", true, false);
}

fn draw_mini_player(c: &mut Canvas, f: &Fonts, s: &UiState) {
    let t = &s.theme;
    let r = MINI_BAR;
    c.round_rect(r, 22.0, t.active_bg);

    // Top progress hairline
    if let Some(tr) = s.current_track {
        let frac = if tr.duration_ms > 0 {
            (s.pos_ms as f32 / tr.duration_ms as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let pw = ((r.width() - 44) as f32 * frac) as i32;
        if pw > 2 {
            c.fill(Rect::new(r.x0 + 22, r.y0 + 4, r.x0 + 22 + pw, r.y0 + 8), t.active_fg);
        }
    }

    // Mini station artwork thumbnail
    let art_idx = s
        .current_track
        .and_then(|tr| STATIONS.iter().position(|&st| st == tr.station))
        .unwrap_or(artwork::ART_CHARACTER);
    artwork::draw_art_sized(c, art_idx, r.x0 + 18, r.y0 + 22, 64, t.active_fg);

    let (title, sub, fav) = if let Some(tr) = s.current_track {
        let st = if s.downloading_id.is_some() {
            "Downloading…".to_string()
        } else {
            tr.station.clone()
        };
        (tr.title.as_str(), st, tr.favorite)
    } else {
        ("Downloading track…", "Saving to Moto".to_string(), false)
    };

    let text_x = r.x0 + 94;
    let text_w = MINI_HEART.x0 - text_x - 10;
    let tf = f.bold(24.0);
    tf.draw(c, &tf.fit(title, text_w), text_x, r.y0 + 48, t.active_fg);
    let sf = f.regular(19.0);
    sf.draw(c, &sf.fit(&sub, text_w), text_x, r.y0 + 80, mix(t.active_fg, t.active_bg, 0.25));

    // Heart
    style::heart(
        c,
        (MINI_HEART.x0 + MINI_HEART.x1) as f32 * 0.5,
        (MINI_HEART.y0 + MINI_HEART.y1) as f32 * 0.5,
        14.0,
        fav,
        t.active_fg,
        t.active_bg,
    );
    // Play / Pause
    let pcx = (MINI_PLAY.x0 + MINI_PLAY.x1) as f32 * 0.5;
    let pcy = (MINI_PLAY.y0 + MINI_PLAY.y1) as f32 * 0.5;
    if s.is_playing {
        style::pause_icon(c, pcx, pcy, 15.0, t.active_fg);
    } else {
        style::play_icon(c, pcx + 2.0, pcy, 15.0, t.active_fg);
    }
    // Next
    style::next_icon(
        c,
        (MINI_NEXT.x0 + MINI_NEXT.x1) as f32 * 0.5,
        (MINI_NEXT.y0 + MINI_NEXT.y1) as f32 * 0.5,
        14.0,
        t.active_fg,
    );
}

fn draw_nav(c: &mut Canvas, f: &Fonts, s: &UiState) {
    let t = &s.theme;
    c.fill(Rect::new(0, NAV_TOP, W as i32, H as i32), t.surface);
    c.fill(Rect::new(24, NAV_TOP, W as i32 - 24, NAV_TOP + 2), t.line);
    let active_tab = match s.view {
        View::Stations | View::Playlist(_) => 0,
        View::Generate => 1,
        View::NowPlaying => 2,
    };
    let nf = f.bold(22.0);
    for (i, label) in ["Stations", "Generate", "Playing"].iter().enumerate() {
        let r = NAV_TABS[i];
        let active = active_tab == i;
        style::pill(c, r, 20.0, active, t);
        let fg = if active { t.active_fg } else { t.ink };
        let lw = nf.width(label);
        let group_w = 24 + 10 + lw;
        let gx = r.x0 + (r.width() - group_w) / 2;
        style::tab_icon(c, i, (gx + 11) as f32, (r.y0 + r.y1) as f32 * 0.5, fg);
        nf.draw(c, label, gx + 34, center_y(r, &nf), fg);
    }
}

fn draw_now_playing(c: &mut Canvas, f: &Fonts, s: &UiState) {
    let t = &s.theme;

    // Header (y = 80..146, safely below 72px notch bar)
    style::outline(c, NP_COLLAPSE, 20.0, t.border, t.card);
    let bf = f.medium(22.0);
    bf.centered(c, "⌄ Back", NP_COLLAPSE.x0, NP_COLLAPSE.x1, center_y(NP_COLLAPSE, &bf), t.ink);

    let station_hdr = s.current_track.map(|tr| tr.station.as_str()).unwrap_or("Locomo Music");
    f.bold(19.0).centered(c, "NOW PLAYING", 156, 552, 102, t.muted);
    let sf = f.bold(24.0);
    sf.centered(c, &sf.fit(station_hdr, 384), 156, 552, 134, t.ink);

    style::outline(c, THEME_BTN, 18.0, t.border, t.card);
    style::theme_icon(
        c,
        (THEME_BTN.x0 + THEME_BTN.x1) as f32 * 0.5,
        (THEME_BTN.y0 + THEME_BTN.y1) as f32 * 0.5,
        t.dark,
        t.ink,
        t.card,
    );

    // Centerpiece: Authentic Mac Locomo `.now-playing-card` with HUGE smooth 264x264 artwork + integrated spectrum!
    let np_card = Rect::new(36, 174, 684, 770);
    style::outline_bold(c, np_card, 28.0, t.border, t.card);

    let art_idx = s
        .current_track
        .and_then(|tr| STATIONS.iter().position(|&st| st == tr.station))
        .unwrap_or(artwork::ART_CHARACTER);
    artwork::draw_art_sized(c, art_idx, (W as i32 - 264) / 2, np_card.y0 + 62, 264, t.ink);

    if s.is_playing || s.downloading_id.is_some() {
        style::locomo_orbit(
            c,
            (np_card.x1 - 44) as f32,
            (np_card.y0 + 44) as f32,
            18.0,
            s.vinyl_angle,
            t.ink,
            t.border,
        );
    }

    // Live 16-band audio spectrum cleanly seated at the bottom of `.now-playing-card`
    let spec_y = np_card.y1 - 36;
    let bar_w = 24;
    let gap = 12;
    let total_w = BANDS as i32 * bar_w + (BANDS as i32 - 1) * gap;
    let x_start = (W as i32 - total_w) / 2;
    for i in 0..BANDS {
        let h = ((s.bands[i] * 142.0) as i32).max(8);
        let x0 = x_start + i as i32 * (bar_w + gap);
        c.round_rect(Rect::new(x0, spec_y - h, x0 + bar_w, spec_y), 6.0, t.ink);
    }

    // Track title, subtitle & Heart toggle
    if let Some(tr) = s.current_track {
        let tf = f.bold(36.0);
        tf.draw(c, &tf.fit(&tr.title, 548), 36, 842, t.ink);
        let cached_txt = if s.local_ids.contains(&tr.id) { "Saved on Moto" } else { "Streaming from Mac" };
        let sub = format!("{}  ·  {}", tr.station, cached_txt);
        f.regular(23.0).draw(c, &sub, 36, 882, t.muted);

        style::heart(
            c,
            (NP_HEART.x0 + NP_HEART.x1) as f32 * 0.5,
            (NP_HEART.y0 + NP_HEART.y1) as f32 * 0.5,
            21.0,
            tr.favorite,
            if tr.favorite { t.ink } else { t.border },
            t.surface,
        );
    } else {
        f.bold(34.0).centered(c, "Nothing Playing", 36, W as i32 - 36, 842, t.ink);
        f.regular(23.0).centered(c, "Pick a song from Favorites or a Station", 36, W as i32 - 36, 882, t.muted);
    }

    // Progress bar & timestamps
    let dur_ms = s.current_track.map(|tr| tr.duration_ms).unwrap_or(0);
    let frac = if dur_ms > 0 { (s.pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
    let bar = Rect::new(36, 938, W as i32 - 36, 950);
    c.round_rect(bar, 6.0, t.line);
    let fill_w = (bar.width() as f32 * frac) as i32;
    if fill_w > 4 {
        c.round_rect(Rect::new(bar.x0, bar.y0, bar.x0 + fill_w, bar.y1), 6.0, t.ink);
    }
    c.circle((bar.x0 + fill_w) as f32, (bar.y0 + bar.y1) as f32 * 0.5, 11.0, t.ink);

    let elapsed = fmt_time(s.pos_ms);
    let total = fmt_time(dur_ms);
    let tf = f.regular(22.0);
    tf.draw(c, &elapsed, bar.x0, 986, t.muted);
    tf.draw(c, &total, bar.x1 - tf.width(&total), 986, t.muted);

    // Transport controls
    let tf20 = f.bold(20.0);
    style::pill(c, NP_SHUFFLE, 20.0, s.shuffle, t);
    tf20.centered(c, "SHF", NP_SHUFFLE.x0, NP_SHUFFLE.x1, center_y(NP_SHUFFLE, &tf20), if s.shuffle { t.active_fg } else { t.ink });

    style::outline(c, NP_PREV, 24.0, t.border, t.card);
    style::prev_icon(c, (NP_PREV.x0 + NP_PREV.x1) as f32 * 0.5, (NP_PREV.y0 + NP_PREV.y1) as f32 * 0.5, 22.0, t.ink);

    c.circle(360.0, 1124.0, 74.0, t.active_bg);
    if s.is_playing {
        style::pause_icon(c, 360.0, 1124.0, 28.0, t.active_fg);
    } else {
        style::play_icon(c, 365.0, 1124.0, 28.0, t.active_fg);
    }

    style::outline(c, NP_NEXT, 24.0, t.border, t.card);
    style::next_icon(c, (NP_NEXT.x0 + NP_NEXT.x1) as f32 * 0.5, (NP_NEXT.y0 + NP_NEXT.y1) as f32 * 0.5, 22.0, t.ink);

    let rep_active = s.repeat > 0;
    let rep_lbl = match s.repeat {
        2 => "REP 1",
        _ => "REP",
    };
    style::pill(c, NP_REPEAT, 20.0, rep_active, t);
    tf20.centered(c, rep_lbl, NP_REPEAT.x0, NP_REPEAT.x1, center_y(NP_REPEAT, &tf20), if rep_active { t.active_fg } else { t.ink });

    // Volume bar (0..15)
    let vf30 = f.bold(30.0);
    style::outline(c, NP_VOL_MINUS, 18.0, t.border, t.card);
    vf30.centered(c, "−", NP_VOL_MINUS.x0, NP_VOL_MINUS.x1, center_y(NP_VOL_MINUS, &vf30), t.ink);

    let vtrack = Rect::new(NP_VOL_BAR.x0, 1300, NP_VOL_BAR.x1, 1312);
    c.round_rect(vtrack, 6.0, t.line);
    let vfill = (vtrack.width() as f32 * (s.volume as f32 / 15.0).clamp(0.0, 1.0)) as i32;
    if vfill > 4 {
        c.round_rect(Rect::new(vtrack.x0, vtrack.y0, vtrack.x0 + vfill, vtrack.y1), 6.0, t.ink);
    }
    c.circle((vtrack.x0 + vfill) as f32, 1306.0, 13.0, t.ink);

    style::outline(c, NP_VOL_PLUS, 18.0, t.border, t.card);
    vf30.centered(c, "+", NP_VOL_PLUS.x0, NP_VOL_PLUS.x1, center_y(NP_VOL_PLUS, &vf30), t.ink);

    if !s.sync_msg.is_empty() {
        f.regular(22.0).centered(c, s.sync_msg, 36, W as i32 - 36, 1420, t.muted);
    }
}
