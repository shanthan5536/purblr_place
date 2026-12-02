use std::sync::atomic::{AtomicU64, Ordering};

use ::rand::SeedableRng;
use macroquad::prelude::*;

mod cakes;
mod pairs;
mod shop;

use cakes::ComfyCakesGame;
use pairs::PurblePairsGame;
use shop::PurbleShopGame;

static RNG_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Creates a seeded `SmallRng` using the miniquad clock so both native and
/// `wasm32-unknown-unknown` builds work without requiring `getrandom`/`wasm-bindgen`.
pub fn make_rng() -> ::rand::rngs::SmallRng {
    let time_bits = macroquad::miniquad::date::now().to_bits();
    let seq = RNG_COUNTER.fetch_add(1, Ordering::Relaxed);
    let seed = time_bits ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    ::rand::rngs::SmallRng::seed_from_u64(seed)
}

/// Shared difficulty levels across all three mini-games.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [
        Difficulty::Beginner,
        Difficulty::Intermediate,
        Difficulty::Advanced,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Beginner => "Beginner",
            Difficulty::Intermediate => "Intermediate",
            Difficulty::Advanced => "Advanced",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            Difficulty::Beginner => Color::from_rgba(68, 176, 108, 255),
            Difficulty::Intermediate => Color::from_rgba(72, 138, 218, 255),
            Difficulty::Advanced => Color::from_rgba(214, 92, 84, 255),
        }
    }
}

/// Top-level application state controlling which screen is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    MainMenu,
    PurbleShop,
    PurblePairs,
    ComfyCakes,
}

/// Shared axis-aligned rectangle check for simple mouse hit-testing.
pub fn point_in_rect(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
    px >= x && px <= x + w && py >= y && py <= y + h
}

/// Draws text horizontally centered around `cx` with `y` as the baseline.
pub fn draw_centered_text(text: &str, cx: f32, y: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    draw_text(text, cx - dims.width * 0.5, y, font_size, color);
}

/// Draws a filled rounded rectangle built from overlapping rectangles and corner circles.
pub fn draw_rounded_rect(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = radius.clamp(0.0, (w * 0.5).min(h * 0.5));
    if r <= 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    draw_rectangle(x + r, y, w - 2.0 * r, h, color);
    draw_rectangle(x, y + r, w, h - 2.0 * r, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

/// Draws a smooth rounded rectangle outline using straight segments and quarter-circle arcs.
pub fn draw_rounded_rect_lines(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    thickness: f32,
    color: Color,
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let r = radius.clamp(0.0, (w * 0.5).min(h * 0.5));
    if r <= 0.5 {
        draw_rectangle_lines(x, y, w, h, thickness, color);
        return;
    }

    // Straight edges.
    draw_line(x + r, y, x + w - r, y, thickness, color);
    draw_line(x + r, y + h, x + w - r, y + h, thickness, color);
    draw_line(x, y + r, x, y + h - r, thickness, color);
    draw_line(x + w, y + r, x + w, y + h - r, thickness, color);

    // 4 corner arcs.
    let corners = [
        (x + w - r, y + r, -std::f32::consts::FRAC_PI_2, 0.0),
        (x + w - r, y + h - r, 0.0, std::f32::consts::FRAC_PI_2),
        (
            x + r,
            y + h - r,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            x + r,
            y + r,
            std::f32::consts::PI,
            std::f32::consts::PI * 1.5,
        ),
    ];
    let steps = 5;
    for (cx, cy, a0, a1) in corners {
        for s in 0..steps {
            let t0 = a0 + (a1 - a0) * (s as f32 / steps as f32);
            let t1 = a0 + (a1 - a0) * ((s + 1) as f32 / steps as f32);
            draw_line(
                cx + t0.cos() * r,
                cy + t0.sin() * r,
                cx + t1.cos() * r,
                cy + t1.sin() * r,
                thickness,
                color,
            );
        }
    }
}

/// Draws a rounded panel with soft multi-layered drop shadow, fill, subtle top sheen, and border.
pub fn draw_rounded_panel(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    fill: Color,
    border: Color,
    border_w: f32,
) {
    draw_rounded_rect(x + 4.0, y + 6.0, w, h, radius, Color::new(0.05, 0.03, 0.1, 0.14));
    draw_rounded_rect(x + 2.0, y + 3.0, w, h, radius, Color::new(0.05, 0.03, 0.1, 0.16));
    draw_rounded_rect(x, y, w, h, radius, fill);
    draw_rounded_rect_lines(x, y, w, h, radius, border_w, border);
}

/// Draws a glossy, rounded procedural button with hover lift and click-press visual feedback.
pub fn draw_button(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    base_color: Color,
    text_color: Color,
    font_size: f32,
) -> bool {
    let (mx, my) = mouse_position();
    let hovered = point_in_rect(mx, my, x, y, w, h);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let clicked = hovered && is_mouse_button_pressed(MouseButton::Left);

    let y_off = if pressed {
        1.5
    } else if hovered {
        -1.5
    } else {
        0.0
    };
    let by = y + y_off;
    let r = (h * 0.28).clamp(6.0, 14.0);

    let fill = if hovered {
        Color::new(
            (base_color.r + 0.08).min(1.0),
            (base_color.g + 0.08).min(1.0),
            (base_color.b + 0.08).min(1.0),
            base_color.a,
        )
    } else {
        base_color
    };

    // Soft drop shadow (smaller when pressed down).
    let shadow_off = if pressed { 2.0 } else { 4.5 };
    draw_rounded_rect(x + 2.0, by + shadow_off, w, h, r, Color::new(0.0, 0.0, 0.0, 0.24));

    // Main button body + subtle glossy top highlight.
    draw_rounded_rect(x, by, w, h, r, fill);
    draw_rounded_rect(
        x + 3.0,
        by + 2.5,
        w - 6.0,
        (h * 0.42).max(4.0),
        (r - 2.0).max(2.0),
        Color::new(1.0, 1.0, 1.0, 0.22),
    );

    let border_col = if hovered {
        Color::from_rgba(255, 224, 120, 255)
    } else {
        Color::new(0.15, 0.12, 0.22, 0.82)
    };
    draw_rounded_rect_lines(x, by, w, h, r, if hovered { 2.5 } else { 2.0 }, border_col);

    let dims = measure_text(label, None, font_size as u16, 1.0);
    let tx = x + (w - dims.width) * 0.5;
    let ty = by + (h + dims.height) * 0.5 - 2.0;
    draw_text(label, tx + 1.0, ty + 1.0, font_size, Color::new(0.0, 0.0, 0.0, 0.28));
    draw_text(label, tx, ty, font_size, text_color);

    clicked
}

/// Draws a cozy striped cottage wallpaper background across `[x, y, w, h]`.
pub fn draw_wallpaper_bg(x: f32, y: f32, w: f32, h: f32, col_a: Color, col_b: Color, stripe_w: f32) {
    draw_rectangle(x, y, w, h, col_a);
    let mut sx = x;
    let mut odd = false;
    while sx < x + w {
        if odd {
            let sw = stripe_w.min(x + w - sx);
            draw_rectangle(sx, y, sw, h, col_b);
        }
        odd = !odd;
        sx += stripe_w;
    }
}

/// Draws warm wood-grain planks across `[x, y, w, h]` for counters, tables, and shelves.
pub fn draw_wood_surface(x: f32, y: f32, w: f32, h: f32, base: Color, grain: Color) {
    draw_rectangle(x, y, w, h, base);
    let plank_h: f32 = 26.0;
    let mut py = y;
    let mut row = 0;
    while py < y + h {
        let ph = plank_h.min(y + h - py);
        // Subtle grain lines within each plank.
        if ph > 8.0 {
            let gy1 = py + ph * 0.35;
            let gy2 = py + ph * 0.68;
            draw_line(x + 8.0, gy1, x + w - 14.0, gy1, 1.3, grain);
            draw_line(x + 22.0, gy2, x + w - 8.0, gy2, 1.0, grain);
        }
        // Plank horizontal seam.
        draw_line(x, py, x + w, py, 1.6, Color::new(0.18, 0.1, 0.04, 0.32));
        // Staggered vertical plank joint.
        let joint_x = x + ((row * 173 + 95) % (w.max(120.0) as usize)) as f32;
        if joint_x > x + 10.0 && joint_x < x + w - 10.0 {
            draw_line(joint_x, py, joint_x, py + ph, 1.5, Color::new(0.18, 0.1, 0.04, 0.28));
        }
        py += plank_h;
        row += 1;
    }
}

/// Draws checkered kitchen tiles across `[x, y, w, h]`.
pub fn draw_checkered_tiles(x: f32, y: f32, w: f32, h: f32, tile_size: f32, col_a: Color, col_b: Color) {
    draw_rectangle(x, y, w, h, col_a);
    let cols = (w / tile_size).ceil() as i32;
    let rows = (h / tile_size).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 1 {
                let tx = x + c as f32 * tile_size;
                let ty = y + r as f32 * tile_size;
                let tw = tile_size.min(x + w - tx);
                let th = tile_size.min(y + h - ty);
                draw_rectangle(tx, ty, tw, th, col_b);
            }
        }
    }
}

/// Draws the persistent header bar with title, active difficulty pill, and Back button.
pub fn draw_top_bar(title: &str, subtitle: &str, difficulty: Difficulty) -> bool {
    let sw = screen_width();
    draw_rectangle(0.0, 0.0, sw, 64.0, Color::from_rgba(46, 36, 74, 255));
    draw_rectangle(0.0, 0.0, sw, 18.0, Color::new(1.0, 1.0, 1.0, 0.06));
    draw_line(0.0, 64.0, sw, 64.0, 3.5, Color::from_rgba(246, 200, 95, 255));

    draw_text(title, 22.0, 33.0, 29.0, WHITE);
    draw_text(subtitle, 22.0, 53.0, 15.0, Color::from_rgba(212, 206, 236, 255));

    // Difficulty badge pill.
    let badge_w = 122.0;
    let badge_x = sw - 318.0;
    if badge_x > 280.0 {
        draw_rounded_rect(badge_x, 16.0, badge_w, 32.0, 10.0, difficulty.accent());
        draw_rounded_rect_lines(badge_x, 16.0, badge_w, 32.0, 10.0, 1.8, WHITE);
        draw_centered_text(difficulty.label(), badge_x + badge_w * 0.5, 37.0, 16.0, WHITE);
    }

    let back_clicked = draw_button(
        sw - 182.0,
        12.0,
        162.0,
        40.0,
        "< Main Menu (Esc)",
        Color::from_rgba(217, 83, 79, 255),
        WHITE,
        16.0,
    );

    back_clicked || is_key_pressed(KeyCode::Escape)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Purble Place - Rust Edition".to_owned(),
        window_width: 1080,
        window_height: 740,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut state = AppState::MainMenu;
    let mut difficulty = Difficulty::Intermediate;
    let mut shop_game = PurbleShopGame::new(difficulty);
    let mut pairs_game = PurblePairsGame::new(difficulty);
    let mut cakes_game = ComfyCakesGame::new(difficulty);

    loop {
        match state {
            AppState::MainMenu => {
                if let Some(next_state) = draw_main_menu(&mut difficulty) {
                    match next_state {
                        AppState::PurbleShop => shop_game = PurbleShopGame::new(difficulty),
                        AppState::PurblePairs => pairs_game = PurblePairsGame::new(difficulty),
                        AppState::ComfyCakes => cakes_game = ComfyCakesGame::new(difficulty),
                        AppState::MainMenu => {}
                    }
                    state = next_state;
                }
            }
            AppState::PurbleShop => {
                if shop_game.update_and_draw() {
                    state = AppState::MainMenu;
                }
            }
            AppState::PurblePairs => {
                if pairs_game.update_and_draw() {
                    state = AppState::MainMenu;
                }
            }
            AppState::ComfyCakes => {
                if cakes_game.update_and_draw() {
                    state = AppState::MainMenu;
                }
            }
        }

        next_frame().await;
    }
}

/// Renders the classic Purble Place town map hub screen with illustrated buildings
/// and a shared difficulty selector.
fn draw_main_menu(difficulty: &mut Difficulty) -> Option<AppState> {
    let sw = screen_width();
    let sh = screen_height();
    let t = get_time() as f32;

    // Multi-band sky gradient.
    clear_background(Color::from_rgba(128, 198, 246, 255));
    draw_rectangle(0.0, sh * 0.18, sw, sh * 0.22, Color::from_rgba(156, 214, 250, 255));
    draw_rectangle(0.0, sh * 0.36, sw, sh * 0.30, Color::from_rgba(188, 228, 252, 255));

    // Glowing sun in top-left sky.
    let sun_x = sw * 0.11;
    let sun_y = 78.0;
    draw_circle(sun_x, sun_y, 50.0, Color::new(1.0, 0.94, 0.55, 0.28));
    draw_circle(sun_x, sun_y, 38.0, Color::from_rgba(255, 232, 110, 255));
    draw_circle(sun_x - 8.0, sun_y - 8.0, 14.0, Color::new(1.0, 1.0, 0.88, 0.55));

    // Drifting puffy clouds tucked cleanly beside the banner.
    let c1x = sw * 0.87 + (t * 6.0).sin() * 10.0;
    draw_cloud(c1x, 66.0, 1.0);
    let c2x = sw * 0.24 + (t * 4.5 + 1.5).sin() * 8.0;
    draw_cloud(c2x, 126.0, 0.72);

    // Distant sage hills + bright foreground town meadow.
    draw_ellipse(sw * 0.20, sh * 0.78, sw * 0.48, 190.0, 0.0, Color::from_rgba(112, 190, 108, 255));
    draw_ellipse(sw * 0.80, sh * 0.78, sw * 0.48, 200.0, 0.0, Color::from_rgba(98, 178, 94, 255));
    draw_rectangle(0.0, sh * 0.72, sw, sh * 0.28, Color::from_rgba(104, 184, 92, 255));
    draw_ellipse(sw * 0.5, sh + 40.0, sw * 0.75, 190.0, 0.0, Color::from_rgba(122, 202, 104, 255));

    // Winding cobblestone town path connecting the 3 cottages.
    let path_y = sh - 66.0;
    draw_rounded_rect(sw * 0.08, path_y, sw * 0.84, 34.0, 17.0, Color::from_rgba(218, 196, 158, 255));
    draw_rounded_rect_lines(sw * 0.08, path_y, sw * 0.84, 34.0, 17.0, 2.0, Color::from_rgba(162, 138, 102, 255));
    for i in 0..14 {
        let sx = sw * 0.11 + i as f32 * (sw * 0.78 / 13.0);
        let sy = path_y + 11.0 + ((i % 2) as f32) * 8.0;
        draw_ellipse(sx, sy, 12.0, 6.0, 0.0, Color::from_rgba(196, 174, 138, 255));
    }

    // --- Town Signboard Title Banner ---
    let banner_w = 480.0_f32.min(sw - 60.0);
    let banner_x = (sw - banner_w) * 0.5;
    draw_rounded_panel(
        banner_x,
        18.0,
        banner_w,
        88.0,
        18.0,
        Color::from_rgba(86, 56, 138, 255),
        Color::from_rgba(255, 214, 102, 255),
        3.5,
    );
    draw_centered_text(
        "PURBLE PLACE",
        sw * 0.5,
        64.0,
        42.0,
        Color::from_rgba(255, 232, 132, 255),
    );
    draw_centered_text(
        "Click a cottage or press 1, 2, 3 to play!",
        sw * 0.5,
        90.0,
        17.0,
        Color::from_rgba(236, 226, 255, 255),
    );

    // --- Shared Difficulty Selector Pill ---
    let diff_bar_w = 430.0_f32.min(sw - 40.0);
    let diff_bar_x = (sw - diff_bar_w) * 0.5;
    let diff_bar_y = 118.0;
    draw_rounded_panel(
        diff_bar_x,
        diff_bar_y,
        diff_bar_w,
        46.0,
        14.0,
        Color::from_rgba(255, 251, 242, 240),
        Color::from_rgba(120, 96, 168, 255),
        2.0,
    );
    draw_text(
        "Difficulty:",
        diff_bar_x + 14.0,
        diff_bar_y + 29.0,
        17.0,
        Color::from_rgba(68, 52, 95, 255),
    );

    let btn_w = ((diff_bar_w - 118.0) / 3.0).max(76.0);
    for (i, &diff) in Difficulty::ALL.iter().enumerate() {
        let bx = diff_bar_x + 104.0 + i as f32 * (btn_w + 5.0);
        let active = *difficulty == diff;
        let fill = if active {
            diff.accent()
        } else {
            Color::from_rgba(218, 210, 230, 255)
        };
        let txt = if active { WHITE } else { Color::from_rgba(65, 55, 85, 255) };
        if draw_button(bx, diff_bar_y + 7.0, btn_w, 32.0, diff.label(), fill, txt, 15.0) {
            *difficulty = diff;
        }
    }

    // --- Three Illustrated Cottages ---
    let gap = 24.0;
    let cottage_w = ((sw - 96.0 - gap * 2.0) / 3.0).clamp(236.0, 304.0);
    let cottage_h = (sh - 258.0).clamp(360.0, 435.0);
    let total_w = cottage_w * 3.0 + gap * 2.0;
    let start_x = (sw - total_w) * 0.5;
    let cottage_y = 182.0;

    let mut chosen: Option<AppState> = None;

    if draw_cottage_building(
        start_x,
        cottage_y,
        cottage_w,
        cottage_h,
        "1. Purble Shop",
        "Crack the secret Purble",
        "look behind the curtain!",
        Color::from_rgba(154, 96, 216, 255),
        Color::from_rgba(116, 62, 178, 255),
        CottageKind::Shop,
    ) || is_key_pressed(KeyCode::Key1)
    {
        chosen = Some(AppState::PurbleShop);
    }

    if draw_cottage_building(
        start_x + cottage_w + gap,
        cottage_y,
        cottage_w,
        cottage_h,
        "2. Purble Pairs",
        "Flip beveled cards & match",
        "pairs with bonus powerups!",
        Color::from_rgba(64, 172, 128, 255),
        Color::from_rgba(44, 134, 98, 255),
        CottageKind::Pairs,
    ) || is_key_pressed(KeyCode::Key2)
    {
        chosen = Some(AppState::PurblePairs);
    }

    if draw_cottage_building(
        start_x + (cottage_w + gap) * 2.0,
        cottage_y,
        cottage_w,
        cottage_h,
        "3. Comfy Cakes",
        "Bake & frost cakes on the",
        "animated assembly line!",
        Color::from_rgba(228, 122, 68, 255),
        Color::from_rgba(182, 84, 44, 255),
        CottageKind::Cakes,
    ) || is_key_pressed(KeyCode::Key3)
    {
        chosen = Some(AppState::ComfyCakes);
    }

    chosen
}

fn draw_cloud(cx: f32, cy: f32, scale: f32) {
    let col = Color::new(1.0, 1.0, 1.0, 0.88);
    draw_circle(cx, cy, 26.0 * scale, col);
    draw_circle(cx - 24.0 * scale, cy + 6.0 * scale, 20.0 * scale, col);
    draw_circle(cx + 24.0 * scale, cy + 6.0 * scale, 22.0 * scale, col);
    draw_circle(cx + 8.0 * scale, cy - 10.0 * scale, 18.0 * scale, col);
}

enum CottageKind {
    Shop,
    Pairs,
    Cakes,
}

fn draw_cottage_building(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    line1: &str,
    line2: &str,
    accent: Color,
    roof_col: Color,
    kind: CottageKind,
) -> bool {
    let (mx, my) = mouse_position();
    let hovered = point_in_rect(mx, my, x, y, w, h);
    let lift = if hovered { -4.0 } else { 0.0 };
    let cy = y + lift;

    let roof_h = 84.0;
    let body_y = cy + roof_h - 8.0;
    let body_h = h - roof_h + 8.0;

    // Ground shadow under the cottage.
    draw_ellipse(
        x + w * 0.5,
        y + h + 4.0,
        w * 0.48,
        14.0,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.22),
    );

    // Chimney + puffing smoke.
    let chim_x = x + w * 0.74;
    let chim_y = cy + 12.0;
    draw_rectangle(chim_x, chim_y, 24.0, 42.0, Color::from_rgba(165, 92, 74, 255));
    draw_rectangle_lines(chim_x, chim_y, 24.0, 42.0, 2.0, Color::from_rgba(80, 42, 32, 255));
    draw_rectangle(chim_x - 3.0, chim_y - 4.0, 30.0, 7.0, Color::from_rgba(135, 72, 56, 255));
    let puff = (get_time() as f32 * 2.0).sin() * 3.0;
    draw_circle(chim_x + 12.0, chim_y - 14.0 + puff, 7.0, Color::new(1.0, 1.0, 1.0, 0.55));
    draw_circle(chim_x + 19.0, chim_y - 26.0 - puff, 9.0, Color::new(1.0, 1.0, 1.0, 0.40));

    // Cottage walls (rounded base).
    let wall_col = Color::from_rgba(255, 248, 232, 255);
    let border_col = if hovered {
        Color::from_rgba(255, 212, 78, 255)
    } else {
        Color::from_rgba(72, 54, 88, 255)
    };
    draw_rounded_panel(
        x + 8.0,
        body_y,
        w - 16.0,
        body_h,
        16.0,
        wall_col,
        border_col,
        if hovered { 3.5 } else { 2.5 },
    );

    // Pitched roof triangle + eaves trim.
    draw_triangle(
        Vec2::new(x - 6.0, body_y + 10.0),
        Vec2::new(x + w + 6.0, body_y + 10.0),
        Vec2::new(x + w * 0.5, cy),
        roof_col,
    );
    draw_triangle(
        Vec2::new(x + 8.0, body_y + 8.0),
        Vec2::new(x + w - 8.0, body_y + 8.0),
        Vec2::new(x + w * 0.5, cy + 12.0),
        accent,
    );
    draw_line(x - 6.0, body_y + 10.0, x + w * 0.5, cy, 3.0, Color::from_rgba(55, 38, 68, 255));
    draw_line(x + w + 6.0, body_y + 10.0, x + w * 0.5, cy, 3.0, Color::from_rgba(55, 38, 68, 255));
    draw_line(x - 6.0, body_y + 10.0, x + w + 6.0, body_y + 10.0, 3.5, Color::from_rgba(55, 38, 68, 255));

    // Striped shop awning beneath the roof.
    let awn_x = x + 16.0;
    let awn_y = body_y + 12.0;
    let awn_w = w - 32.0;
    let stripes = 7;
    let sw_s = awn_w / stripes as f32;
    for s in 0..stripes {
        let sc = if s % 2 == 0 {
            accent
        } else {
            Color::from_rgba(255, 250, 240, 255)
        };
        draw_rectangle(awn_x + s as f32 * sw_s, awn_y, sw_s + 0.5, 16.0, sc);
        draw_circle(awn_x + (s as f32 + 0.5) * sw_s, awn_y + 16.0, sw_s * 0.5, sc);
    }

    // Hanging signboard title.
    let sign_y = awn_y + 28.0;
    draw_rounded_rect(x + 22.0, sign_y, w - 44.0, 34.0, 10.0, accent);
    draw_rounded_rect_lines(x + 22.0, sign_y, w - 44.0, 34.0, 10.0, 2.0, Color::from_rgba(58, 42, 74, 255));
    draw_centered_text(title, x + w * 0.5, sign_y + 24.0, 21.0, WHITE);

    // Big illustrated shop window showing mini preview inside.
    let win_w = w - 64.0;
    let win_h = (body_h - 196.0).clamp(84.0, 128.0);
    let win_x = x + (w - win_w) * 0.5;
    let win_y = sign_y + 44.0;
    draw_rounded_rect(win_x, win_y, win_w, win_h, 14.0, Color::from_rgba(68, 52, 98, 255));
    draw_rounded_rect(win_x + 4.0, win_y + 4.0, win_w - 8.0, win_h - 8.0, 11.0, Color::from_rgba(235, 244, 255, 255));
    draw_rounded_rect_lines(win_x, win_y, win_w, win_h, 14.0, 2.5, Color::from_rgba(95, 75, 118, 255));

    let icx = x + w * 0.5;
    let icy = win_y + win_h * 0.54;
    match kind {
        CottageKind::Shop => {
            draw_circle(icx, icy + 8.0, 26.0, Color::from_rgba(176, 124, 232, 255));
            draw_circle_lines(icx, icy + 8.0, 26.0, 2.0, Color::from_rgba(62, 40, 92, 255));
            draw_triangle(
                Vec2::new(icx - 20.0, icy - 12.0),
                Vec2::new(icx + 20.0, icy - 12.0),
                Vec2::new(icx, icy - 44.0),
                Color::from_rgba(235, 76, 76, 255),
            );
            draw_circle(icx, icy - 44.0, 5.0, WHITE);
            draw_circle_lines(icx, icy - 44.0, 5.0, 1.5, Color::from_rgba(62, 40, 92, 255));
            draw_circle(icx - 9.0, icy + 2.0, 5.5, WHITE);
            draw_circle(icx + 9.0, icy + 2.0, 5.5, WHITE);
            draw_circle(icx - 9.0, icy + 2.0, 2.8, Color::from_rgba(48, 128, 224, 255));
            draw_circle(icx + 9.0, icy + 2.0, 2.8, Color::from_rgba(48, 128, 224, 255));
            draw_circle(icx, icy + 11.0, 4.5, Color::from_rgba(245, 198, 48, 255));
            draw_line(icx - 9.0, icy + 20.0, icx + 9.0, icy + 20.0, 2.8, Color::from_rgba(225, 68, 92, 255));
        }
        CottageKind::Pairs => {
            draw_rounded_rect(icx - 38.0, icy - 28.0, 44.0, 56.0, 7.0, Color::from_rgba(56, 148, 114, 255));
            draw_rounded_rect_lines(icx - 38.0, icy - 28.0, 44.0, 56.0, 7.0, 2.0, WHITE);
            draw_rounded_rect(icx - 6.0, icy - 18.0, 46.0, 58.0, 7.0, Color::from_rgba(255, 250, 232, 255));
            draw_rounded_rect_lines(icx - 6.0, icy - 18.0, 46.0, 58.0, 7.0, 2.5, accent);
            draw_poly(icx + 17.0, icy + 11.0, 5, 13.0, -18.0, Color::from_rgba(245, 185, 45, 255));
        }
        CottageKind::Cakes => {
            draw_rectangle(icx - 34.0, icy + 18.0, 68.0, 10.0, Color::from_rgba(190, 198, 210, 255));
            draw_rectangle(icx - 28.0, icy - 2.0, 56.0, 20.0, Color::from_rgba(116, 68, 44, 255));
            draw_rounded_rect(icx - 31.0, icy - 12.0, 62.0, 14.0, 6.0, Color::from_rgba(255, 142, 188, 255));
            draw_circle(icx, icy - 20.0, 8.0, Color::from_rgba(224, 38, 52, 255));
            draw_line(icx, icy - 26.0, icx + 6.0, icy - 35.0, 2.0, Color::from_rgba(68, 148, 55, 255));
        }
    }

    // Window flower box & shrubs at base.
    draw_rectangle(win_x - 4.0, win_y + win_h - 4.0, win_w + 8.0, 10.0, Color::from_rgba(148, 92, 54, 255));
    draw_circle(x + 22.0, body_y + body_h - 10.0, 12.0, Color::from_rgba(78, 162, 74, 255));
    draw_circle(x + w - 22.0, body_y + body_h - 10.0, 12.0, Color::from_rgba(78, 162, 74, 255));

    // Description plaque with generous horizontal margin.
    let desc_y = win_y + win_h + 16.0;
    draw_centered_text(line1, x + w * 0.5, desc_y + 14.0, 16.0, Color::from_rgba(68, 58, 84, 255));
    draw_centered_text(line2, x + w * 0.5, desc_y + 34.0, 16.0, Color::from_rgba(68, 58, 84, 255));

    // Play button tucked neatly inside the bottom of the cottage wall.
    let btn_clicked = draw_button(
        x + 36.0,
        body_y + body_h - 54.0,
        w - 72.0,
        40.0,
        "Enter Cottage",
        accent,
        WHITE,
        19.0,
    );

    btn_clicked || (hovered && is_mouse_button_pressed(MouseButton::Left))
}
