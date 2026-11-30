//! Locomo Music design tokens (exact Mac/iPad Acid Yellow Light & Ink Dark themes),
//! vector icons, rotary song-length dial, and smooth Locomo animations.
use violet::{canvas::mix, Canvas, Color, Fonts, Rect};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub dark: bool,
    pub surface: Color,
    pub card: Color,
    pub card_alt: Color,
    pub ink: Color,
    pub muted: Color,
    pub line: Color,
    pub border: Color,
    pub active_bg: Color,
    pub active_fg: Color,
    pub danger: Color,
    pub ok: Color,
}

impl Theme {
    /// Signature Mac/iPad Locomo Music Light theme (#cde50b acid yellow + #191919 ink).
    pub const LIGHT: Theme = Theme {
        dark: false,
        surface: 0xff_cd_e5_0b,
        card: 0xff_c4_dc_0b,       // color-mix(#191919 5%, #cde50b)
        card_alt: 0xff_ba_d1_0c,   // color-mix(#191919 10%, #cde50b)
        ink: 0xff_19_19_19,
        muted: 0xff_4c_54_0f,      // color-mix(#191919 66%, #cde50b)
        line: 0xff_9f_b2_0e,       // color-mix(#191919 25%, #cde50b)
        border: 0xff_74_82_12,     // color-mix(#191919 48%, #cde50b)
        active_bg: 0xff_19_19_19,
        active_fg: 0xff_cd_e5_0b,
        danger: 0xff_74_18_18,
        ok: 0xff_18_54_1c,
    };

    /// Signature Mac/iPad Locomo Music Dark theme (#191919 ink + #cde50b acid yellow).
    pub const DARK: Theme = Theme {
        dark: true,
        surface: 0xff_19_19_19,
        card: 0xff_21_22_18,       // color-mix(#cde50b 5%, #191919)
        card_alt: 0xff_2a_2c_17,   // color-mix(#cde50b 10%, #191919)
        ink: 0xff_cd_e5_0b,
        muted: 0xff_8e_9c_10,      // color-mix(#cde50b 65%, #191919)
        line: 0xff_3b_40_16,       // color-mix(#cde50b 22%, #191919)
        border: 0xff_6a_75_13,     // color-mix(#cde50b 45%, #191919)
        active_bg: 0xff_cd_e5_0b,
        active_fg: 0xff_19_19_19,
        danger: 0xff_ff_9b_9b,
        ok: 0xff_9e_e6_48,
    };

    pub fn get(dark: bool) -> Theme {
        if dark { Self::DARK } else { Self::LIGHT }
    }
}

/// Draw a crisp 2px rounded border over `bg`.
pub fn outline(c: &mut Canvas, r: Rect, radius: f32, border: Color, bg: Color) {
    c.round_rect(r, radius, border);
    c.round_rect(r.inset(2), (radius - 2.0).max(0.0), bg);
}

/// Draw a bold 3px rounded border over `bg` (for hero / active cards).
pub fn outline_bold(c: &mut Canvas, r: Rect, radius: f32, border: Color, bg: Color) {
    c.round_rect(r, radius, border);
    c.round_rect(r.inset(3), (radius - 3.0).max(0.0), bg);
}

/// Draw a solid pill (when active) or outlined pill button.
pub fn pill(c: &mut Canvas, r: Rect, radius: f32, active: bool, t: &Theme) {
    if active {
        c.round_rect(r, radius, t.active_bg);
    } else {
        outline(c, r, radius, t.border, t.card);
    }
}

/// Exact Mac Locomo `@keyframes locomo-orbit` animated indicator (1.2s linear orbit).
pub fn locomo_orbit(c: &mut Canvas, cx: f32, cy: f32, r: f32, angle: f32, fg: Color, track: Color) {
    c.ring(cx, cy, r, 2.2, track);
    // Subtle comet trail
    for step in [0.42f32, 0.22] {
        let a = angle - step;
        let (sa, ca) = a.sin_cos();
        let tr = if step > 0.3 { 3.2 } else { 4.4 };
        c.circle(cx + ca * r, cy + sa * r, tr, mix(fg, track, 0.5));
    }
    let (sa, ca) = angle.sin_cos();
    c.circle(cx + ca * r, cy + sa * r, 5.6, fg);
    c.circle(cx, cy, 3.6, fg);
}

/// Authentic Mac Locomo `.song-length-dial` tactile rotary dial!
pub fn draw_length_dial(
    c: &mut Canvas,
    f: &Fonts,
    cx: f32,
    cy: f32,
    radius: f32,
    selected_idx: usize,
    total_steps: usize,
    value_label: &str,
    t: &Theme,
) {
    // 12 radial ticks around the outside (-135 deg to +135 deg)
    let start_deg = -225.0f32;
    let span_deg = 270.0f32;
    let steps = total_steps.max(2);
    for i in 0..steps {
        let frac = i as f32 / (steps - 1) as f32;
        let ang = (start_deg + frac * span_deg).to_radians();
        let (sa, ca) = ang.sin_cos();
        let is_sel = i == selected_idx;
        let r0 = radius + 6.0;
        let r1 = radius + if is_sel { 22.0 } else { 14.0 };
        let w = if is_sel { 5.0 } else { 3.0 };
        let col = if is_sel { t.ink } else { t.border };
        c.line(cx + ca * r0, cy + sa * r0, cx + ca * r1, cy + sa * r1, w, col);
    }

    // Outer recessed knob ring + fill
    c.circle(cx, cy, radius, t.ink);
    c.circle(cx, cy, radius - 4.0, t.card);

    // Indicator needle pointing to selected angle
    let sel_frac = selected_idx as f32 / (steps - 1) as f32;
    let sel_ang = (start_deg + sel_frac * span_deg).to_radians();
    let (sa, ca) = sel_ang.sin_cos();
    c.line(
        cx + ca * (radius - 26.0),
        cy + sa * (radius - 26.0),
        cx + ca * (radius - 10.0),
        cy + sa * (radius - 10.0),
        6.0,
        t.ink,
    );

    // Bold centered value inside dial
    let vf = f.bold(28.0);
    let vy = cy.round() as i32 + (vf.ascent() + vf.descent()) / 2;
    vf.centered(c, value_label, (cx - radius) as i32, (cx + radius) as i32, vy, t.ink);
}

/// Crisp heart icon (filled or outlined) centered at (cx, cy) with half-size `s`.
pub fn heart(c: &mut Canvas, cx: f32, cy: f32, s: f32, filled: bool, color: Color, bg: Color) {
    let r = s * 0.52;
    let lx = cx - s * 0.44;
    let rx = cx + s * 0.44;
    let ty = cy - s * 0.18;
    if filled {
        c.circle(lx, ty, r, color);
        c.circle(rx, ty, r, color);
        c.triangle(
            [
                [cx - s * 0.92, ty + r * 0.25],
                [cx + s * 0.92, ty + r * 0.25],
                [cx, cy + s * 0.98],
            ],
            color,
        );
    } else {
        heart(c, cx, cy, s, true, color, bg);
        heart(c, cx, cy, s * 0.66, true, bg, bg);
    }
}

/// Play triangle centered at (cx, cy).
pub fn play_icon(c: &mut Canvas, cx: f32, cy: f32, s: f32, color: Color) {
    c.triangle(
        [
            [cx - s * 0.52, cy - s * 0.80],
            [cx - s * 0.52, cy + s * 0.80],
            [cx + s * 0.88, cy],
        ],
        color,
    );
}

/// Pause bars centered at (cx, cy).
pub fn pause_icon(c: &mut Canvas, cx: f32, cy: f32, s: f32, color: Color) {
    let bw = (s * 0.40).round() as i32;
    let bh = (s * 0.80).round() as i32;
    let gap = (s * 0.24).round() as i32;
    let x = cx.round() as i32;
    let y = cy.round() as i32;
    c.round_rect(Rect::new(x - gap - bw, y - bh, x - gap, y + bh), 3.0, color);
    c.round_rect(Rect::new(x + gap, y - bh, x + gap + bw, y + bh), 3.0, color);
}

/// Next/skip-forward icon centered at (cx, cy).
pub fn next_icon(c: &mut Canvas, cx: f32, cy: f32, s: f32, color: Color) {
    c.triangle(
        [
            [cx - s * 0.72, cy - s * 0.70],
            [cx - s * 0.72, cy + s * 0.70],
            [cx + s * 0.40, cy],
        ],
        color,
    );
    let bx = (cx + s * 0.46).round() as i32;
    let bw = (s * 0.28).max(4.0).round() as i32;
    let bh = (s * 0.70).round() as i32;
    let y = cy.round() as i32;
    c.round_rect(Rect::new(bx, y - bh, bx + bw, y + bh), 2.0, color);
}

/// Previous/skip-back icon centered at (cx, cy).
pub fn prev_icon(c: &mut Canvas, cx: f32, cy: f32, s: f32, color: Color) {
    c.triangle(
        [
            [cx + s * 0.72, cy - s * 0.70],
            [cx + s * 0.72, cy + s * 0.70],
            [cx - s * 0.40, cy],
        ],
        color,
    );
    let bx = (cx - s * 0.74).round() as i32;
    let bw = (s * 0.28).max(4.0).round() as i32;
    let bh = (s * 0.70).round() as i32;
    let y = cy.round() as i32;
    c.round_rect(Rect::new(bx, y - bh, bx + bw, y + bh), 2.0, color);
}

/// Smooth animated 4-bar equalizer icon for active track rows.
pub fn eq_bars(c: &mut Canvas, cx: i32, cy: i32, angle: f32, playing: bool, color: Color) {
    let freqs = [1.0f32, 1.45, 1.85, 1.25];
    let phases = [0.0f32, 1.3, 2.6, 0.7];
    let base_y = cy + 13;
    for i in 0..4 {
        let h = if playing {
            let v = ((angle * freqs[i] + phases[i]).sin() * 0.5 + 0.5) * 20.0;
            (7.0 + v).round() as i32
        } else {
            [8, 13, 10, 7][i]
        };
        let x0 = cx - 15 + (i as i32) * 8;
        c.round_rect(Rect::new(x0, base_y - h, x0 + 5, base_y), 2.5, color);
    }
}

/// Sun/Moon theme icon centered at (cx, cy).
pub fn theme_icon(c: &mut Canvas, cx: f32, cy: f32, dark: bool, color: Color, bg: Color) {
    if dark {
        c.circle(cx, cy, 7.5, color);
        for i in 0..8 {
            let a = (i as f32) * std::f32::consts::FRAC_PI_4;
            let (s, co) = a.sin_cos();
            c.line(cx + co * 11.0, cy + s * 11.0, cx + co * 14.5, cy + s * 14.5, 2.4, color);
        }
    } else {
        c.circle(cx, cy, 11.5, color);
        c.circle(cx + 5.2, cy - 3.2, 10.0, bg);
    }
}

/// Magnifying glass search icon centered at (cx, cy).
pub fn search_icon(c: &mut Canvas, cx: f32, cy: f32, color: Color) {
    c.ring(cx - 3.0, cy - 3.0, 9.0, 2.6, color);
    c.line(cx + 3.8, cy + 3.8, cx + 11.0, cy + 11.0, 3.0, color);
}

/// Compact tab icons (Stations 2x2 grid, Generate sparkle, Playing waveform).
pub fn tab_icon(c: &mut Canvas, tab: usize, cx: f32, cy: f32, color: Color) {
    let x = cx.round() as i32;
    let y = cy.round() as i32;
    match tab {
        0 => {
            // 2x2 rounded grid
            for (dx, dy) in [(-10, -10), (2, -10), (-10, 2), (2, 2)] {
                c.round_rect(Rect::new(x + dx, y + dy, x + dx + 8, y + dy + 8), 2.5, color);
            }
        }
        1 => {
            // 4-point sparkle / orbit star
            c.triangle([[cx, cy - 11.0], [cx + 4.0, cy], [cx - 4.0, cy]], color);
            c.triangle([[cx, cy + 11.0], [cx + 4.0, cy], [cx - 4.0, cy]], color);
            c.triangle([[cx - 11.0, cy], [cx, cy - 4.0], [cx, cy + 4.0]], color);
            c.triangle([[cx + 11.0, cy], [cx, cy - 4.0], [cx, cy + 4.0]], color);
        }
        _ => {
            // 3-bar sound wave
            c.round_rect(Rect::new(x - 10, y - 5, x - 6, y + 6), 2.0, color);
            c.round_rect(Rect::new(x - 2, y - 10, x + 2, y + 10), 2.0, color);
            c.round_rect(Rect::new(x + 6, y - 7, x + 10, y + 7), 2.0, color);
        }
    }
}

pub fn fmt_time(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}
