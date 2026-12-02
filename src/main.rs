use std::sync::atomic::{AtomicU64, Ordering};

use macroquad::prelude::*;
use rand::SeedableRng;

mod cakes;
mod pairs;
mod shop;

use cakes::ComfyCakesGame;
use pairs::PurblePairsGame;
use shop::PurbleShopGame;

static RNG_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Creates a seeded `SmallRng` using the miniquad clock so both native and
/// `wasm32-unknown-unknown` builds work without requiring `getrandom`/`wasm-bindgen`.
pub fn make_rng() -> rand::rngs::SmallRng {
    let time_bits = macroquad::miniquad::date::now().to_bits();
    let seq = RNG_COUNTER.fetch_add(1, Ordering::Relaxed);
    let seed = time_bits ^ seq.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    rand::rngs::SmallRng::seed_from_u64(seed)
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

/// Draws a rounded-look procedural button and returns `true` if clicked this frame.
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
    let clicked = hovered && is_mouse_button_pressed(MouseButton::Left);

    // Subtle lift/brighten effect when hovered.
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

    // Drop shadow for tactile 2D depth.
    draw_rectangle(x + 3.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(x, y, w, h, fill);
    draw_rectangle_lines(x, y, w, h, 2.5, Color::new(0.18, 0.16, 0.24, 0.85));

    let dims = measure_text(label, None, font_size as u16, 1.0);
    let tx = x + (w - dims.width) * 0.5;
    let ty = y + (h + dims.height) * 0.5 - 2.0;
    draw_text(label, tx, ty, font_size, text_color);

    clicked
}

/// Draws the persistent header bar with title and "Back to Menu" button inside mini-games.
pub fn draw_top_bar(title: &str, subtitle: &str) -> bool {
    let sw = screen_width();
    draw_rectangle(0.0, 0.0, sw, 64.0, Color::from_rgba(45, 38, 72, 255));
    draw_line(0.0, 64.0, sw, 64.0, 3.0, Color::from_rgba(246, 200, 95, 255));

    draw_text(title, 24.0, 34.0, 30.0, WHITE);
    draw_text(subtitle, 24.0, 54.0, 16.0, Color::from_rgba(210, 205, 235, 255));

    let back_clicked = draw_button(
        sw - 175.0,
        12.0,
        155.0,
        40.0,
        "< Main Menu (Esc)",
        Color::from_rgba(217, 83, 79, 255),
        WHITE,
        17.0,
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
    let mut shop_game = PurbleShopGame::new();
    let mut pairs_game = PurblePairsGame::new();
    let mut cakes_game = ComfyCakesGame::new();

    loop {
        match state {
            AppState::MainMenu => {
                if let Some(next_state) = draw_main_menu() {
                    match next_state {
                        AppState::PurbleShop => shop_game = PurbleShopGame::new(),
                        AppState::PurblePairs => pairs_game = PurblePairsGame::new(),
                        AppState::ComfyCakes => cakes_game = ComfyCakesGame::new(),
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

/// Renders the Purble Place hub screen and returns the selected mini-game state if launched.
fn draw_main_menu() -> Option<AppState> {
    let sw = screen_width();
    let sh = screen_height();

    // Cozy pastel sky and rolling hills background.
    clear_background(Color::from_rgba(148, 208, 248, 255));
    draw_circle(sw * 0.14, sh * 0.18, 46.0, Color::from_rgba(255, 235, 120, 255));
    draw_circle(sw * 0.78, sh * 0.16, 36.0, Color::new(1.0, 1.0, 1.0, 0.8));
    draw_circle(sw * 0.82, sh * 0.17, 28.0, Color::new(1.0, 1.0, 1.0, 0.8));
    draw_circle(sw * 0.75, sh * 0.17, 26.0, Color::new(1.0, 1.0, 1.0, 0.8));

    // Green hills at the bottom.
    draw_ellipse(sw * 0.25, sh + 40.0, sw * 0.45, 190.0, 0.0, Color::from_rgba(115, 195, 95, 255));
    draw_ellipse(sw * 0.78, sh + 50.0, sw * 0.45, 210.0, 0.0, Color::from_rgba(95, 175, 80, 255));

    // Title banner.
    let banner_w = 520.0_f32.min(sw - 40.0);
    let banner_x = (sw - banner_w) * 0.5;
    draw_rectangle(banner_x + 4.0, 34.0, banner_w, 96.0, Color::new(0.0, 0.0, 0.0, 0.18));
    draw_rectangle(banner_x, 30.0, banner_w, 96.0, Color::from_rgba(88, 60, 138, 255));
    draw_rectangle_lines(banner_x, 30.0, banner_w, 96.0, 4.0, Color::from_rgba(255, 215, 100, 255));

    draw_centered_text("PURBLE PLACE", sw * 0.5, 80.0, 46.0, Color::from_rgba(255, 232, 130, 255));
    draw_centered_text(
        "Choose a cottage to play! (Keys 1, 2, 3)",
        sw * 0.5,
        108.0,
        19.0,
        Color::from_rgba(235, 225, 255, 255),
    );

    // Three game cards arranged horizontally.
    let card_w = ((sw - 120.0) / 3.0).clamp(240.0, 310.0);
    let card_h = 390.0;
    let gap = 28.0;
    let total_w = card_w * 3.0 + gap * 2.0;
    let start_x = (sw - total_w) * 0.5;
    let card_y = (sh - card_h) * 0.5 + 40.0;

    let mut chosen: Option<AppState> = None;

    // Card 1: Purble Shop
    if draw_menu_card(
        start_x,
        card_y,
        card_w,
        card_h,
        "1. Purble Shop",
        "Crack the secret 4-feature\nPurble look in 8 guesses!",
        Color::from_rgba(165, 118, 220, 255),
        MenuIcon::Shop,
    ) || is_key_pressed(KeyCode::Key1)
    {
        chosen = Some(AppState::PurbleShop);
    }

    // Card 2: Purble Pairs
    if draw_menu_card(
        start_x + card_w + gap,
        card_y,
        card_w,
        card_h,
        "2. Purble Pairs",
        "Match pairs on a 6x6 board\nwith bonus time & peek cards!",
        Color::from_rgba(72, 178, 136, 255),
        MenuIcon::Pairs,
    ) || is_key_pressed(KeyCode::Key2)
    {
        chosen = Some(AppState::PurblePairs);
    }

    // Card 3: Comfy Cakes
    if draw_menu_card(
        start_x + (card_w + gap) * 2.0,
        card_y,
        card_w,
        card_h,
        "3. Comfy Cakes",
        "Assemble custom cakes along\nthe bakery conveyor belt!",
        Color::from_rgba(232, 132, 76, 255),
        MenuIcon::Cakes,
    ) || is_key_pressed(KeyCode::Key3)
    {
        chosen = Some(AppState::ComfyCakes);
    }

    chosen
}

enum MenuIcon {
    Shop,
    Pairs,
    Cakes,
}

fn draw_menu_card(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    desc: &str,
    accent: Color,
    icon: MenuIcon,
) -> bool {
    let (mx, my) = mouse_position();
    let hovered = point_in_rect(mx, my, x, y, w, h);

    // Card shadow and body.
    draw_rectangle(x + 5.0, y + 6.0, w, h, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(x, y, w, h, Color::from_rgba(255, 252, 245, 255));
    draw_rectangle(x, y, w, 58.0, accent);
    let border = if hovered {
        Color::from_rgba(255, 200, 60, 255)
    } else {
        Color::from_rgba(60, 50, 80, 255)
    };
    draw_rectangle_lines(x, y, w, h, if hovered { 4.0 } else { 2.5 }, border);

    draw_centered_text(title, x + w * 0.5, y + 38.0, 25.0, WHITE);

    // Procedural illustration preview inside each card.
    let icx = x + w * 0.5;
    let icy = y + 145.0;
    draw_circle(icx, icy, 62.0, Color::from_rgba(240, 236, 248, 255));
    draw_circle_lines(icx, icy, 62.0, 2.0, Color::from_rgba(205, 198, 220, 255));

    match icon {
        MenuIcon::Shop => {
            // Mini Purble character with party hat.
            draw_circle(icx, icy + 12.0, 30.0, Color::from_rgba(145, 95, 210, 255));
            draw_triangle(
                Vec2::new(icx - 22.0, icy - 12.0),
                Vec2::new(icx + 22.0, icy - 12.0),
                Vec2::new(icx, icy - 50.0),
                Color::from_rgba(245, 85, 85, 255),
            );
            draw_circle(icx - 10.0, icy + 6.0, 5.0, WHITE);
            draw_circle(icx + 10.0, icy + 6.0, 5.0, WHITE);
            draw_circle(icx - 10.0, icy + 6.0, 2.5, BLACK);
            draw_circle(icx + 10.0, icy + 6.0, 2.5, BLACK);
            draw_circle(icx, icy + 16.0, 4.5, Color::from_rgba(255, 215, 70, 255));
            draw_line(icx - 10.0, icy + 26.0, icx + 10.0, icy + 26.0, 3.0, WHITE);
        }
        MenuIcon::Pairs => {
            // Two overlapping cards with star emblem.
            draw_rectangle(icx - 36.0, icy - 26.0, 44.0, 56.0, Color::from_rgba(70, 150, 220, 255));
            draw_rectangle_lines(icx - 36.0, icy - 26.0, 44.0, 56.0, 2.0, WHITE);
            draw_rectangle(icx - 6.0, icy - 14.0, 44.0, 56.0, Color::from_rgba(255, 245, 215, 255));
            draw_rectangle_lines(icx - 6.0, icy - 14.0, 44.0, 56.0, 2.5, accent);
            draw_poly(icx + 16.0, icy + 14.0, 5, 13.0, -18.0, Color::from_rgba(245, 185, 45, 255));
        }
        MenuIcon::Cakes => {
            // Tiered cake with cherry.
            draw_rectangle(icx - 34.0, icy + 18.0, 68.0, 14.0, Color::from_rgba(180, 185, 195, 255));
            draw_rectangle(icx - 28.0, icy - 4.0, 56.0, 22.0, Color::from_rgba(120, 72, 48, 255));
            draw_rectangle(icx - 30.0, icy - 12.0, 60.0, 12.0, Color::from_rgba(255, 155, 195, 255));
            draw_circle(icx, icy - 20.0, 8.0, Color::from_rgba(220, 40, 55, 255));
        }
    }

    // Two-line description.
    for (i, line) in desc.lines().enumerate() {
        draw_centered_text(
            line,
            x + w * 0.5,
            y + 246.0 + i as f32 * 24.0,
            18.0,
            Color::from_rgba(70, 65, 85, 255),
        );
    }

    let btn_clicked = draw_button(
        x + 28.0,
        y + h - 66.0,
        w - 56.0,
        44.0,
        "Play Now",
        accent,
        WHITE,
        21.0,
    );

    btn_clicked || (hovered && is_mouse_button_pressed(MouseButton::Left))
}
