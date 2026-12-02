use macroquad::prelude::*;
use rand::seq::SliceRandom;

use crate::{draw_button, draw_centered_text, draw_top_bar, point_in_rect};

const GRID_SIZE: usize = 6;
const TOTAL_CARDS: usize = GRID_SIZE * GRID_SIZE; // 36 cards = 18 pairs
const TOTAL_PAIRS: usize = TOTAL_CARDS / 2;
const START_TIME_SECS: f32 = 120.0;
const EXTRA_TIME_BONUS: f32 = 20.0;
const PEEK_DURATION_SECS: f32 = 2.5;
const MISMATCH_DELAY_SECS: f32 = 0.75;

/// Identifies each of the 18 pairs on the 6x6 grid:
/// 16 standard icon pairs plus 2 special bonus pairs (Extra Time and Peek).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    Standard(u8),
    ExtraTime,
    Peek,
}

/// Represents a single card tile in the 6x6 memory grid.
#[derive(Debug, Clone, Copy)]
pub struct Card {
    pub kind: CardKind,
    pub face_up: bool,
    pub matched: bool,
    /// Animation progress in `[0.0, 1.0]` where `0.0` is face-down and `1.0` is face-up.
    pub flip_anim: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairsStatus {
    Playing,
    Won,
    TimeUp,
}

/// Owns all state for a round of Purble Pairs.
pub struct PurblePairsGame {
    cards: Vec<Card>,
    first_pick: Option<usize>,
    /// Holds two mismatched card indices while the player sees them before flipping back.
    mismatch_hold: Option<(usize, usize, f32)>,
    moves: u32,
    matched_pairs: usize,
    time_left: f32,
    peek_timer: f32,
    banner_msg: String,
    banner_timer: f32,
    status: PairsStatus,
}

impl PurblePairsGame {
    /// Builds and shuffles a fresh 6x6 deck (16 standard pairs + Extra Time pair + Peek pair).
    pub fn new() -> Self {
        let mut deck_kinds = Vec::with_capacity(TOTAL_CARDS);

        for id in 0..16u8 {
            deck_kinds.push(CardKind::Standard(id));
            deck_kinds.push(CardKind::Standard(id));
        }
        // 2 special bonus pairs so every card in the 6x6 grid has a matching partner.
        deck_kinds.push(CardKind::ExtraTime);
        deck_kinds.push(CardKind::ExtraTime);
        deck_kinds.push(CardKind::Peek);
        deck_kinds.push(CardKind::Peek);

        let mut rng = crate::make_rng();
        deck_kinds.shuffle(&mut rng);

        let cards = deck_kinds
            .into_iter()
            .map(|kind| Card {
                kind,
                face_up: false,
                matched: false,
                flip_anim: 0.0,
            })
            .collect();

        Self {
            cards,
            first_pick: None,
            mismatch_hold: None,
            moves: 0,
            matched_pairs: 0,
            time_left: START_TIME_SECS,
            peek_timer: 0.0,
            banner_msg: "Find all 18 pairs! Match Clock (+20s) or Peek (2.5s reveal)!".to_owned(),
            banner_timer: 4.5,
            status: PairsStatus::Playing,
        }
    }

    fn update(&mut self, dt: f32) {
        // Animate all cards smoothly toward their visual target state.
        let peeking = self.peek_timer > 0.0;
        for card in &mut self.cards {
            let target = if card.matched || card.face_up || peeking {
                1.0
            } else {
                0.0
            };
            let speed = 8.5 * dt;
            if card.flip_anim < target {
                card.flip_anim = (card.flip_anim + speed).min(target);
            } else if card.flip_anim > target {
                card.flip_anim = (card.flip_anim - speed).max(target);
            }
        }

        if self.banner_timer > 0.0 {
            self.banner_timer = (self.banner_timer - dt).max(0.0);
        }

        if self.status != PairsStatus::Playing {
            return;
        }

        // Tick countdown timer.
        self.time_left = (self.time_left - dt).max(0.0);
        if self.time_left <= 0.0 {
            self.status = PairsStatus::TimeUp;
            return;
        }

        if self.peek_timer > 0.0 {
            self.peek_timer = (self.peek_timer - dt).max(0.0);
        }

        // Resolve delayed mismatch flip-back.
        if let Some((a, b, mut timer)) = self.mismatch_hold {
            timer -= dt;
            if timer <= 0.0 {
                self.cards[a].face_up = false;
                self.cards[b].face_up = false;
                self.mismatch_hold = None;
            } else {
                self.mismatch_hold = Some((a, b, timer));
            }
        }
    }

    fn handle_card_click(&mut self, idx: usize) {
        if self.status != PairsStatus::Playing || self.mismatch_hold.is_some() {
            return;
        }

        if self.cards[idx].matched || self.cards[idx].face_up {
            return;
        }

        self.cards[idx].face_up = true;

        match self.first_pick {
            None => {
                self.first_pick = Some(idx);
            }
            Some(first_idx) => {
                self.first_pick = None;
                self.moves += 1;

                if self.cards[first_idx].kind == self.cards[idx].kind {
                    // Match found!
                    self.cards[first_idx].matched = true;
                    self.cards[idx].matched = true;
                    self.matched_pairs += 1;

                    match self.cards[idx].kind {
                        CardKind::ExtraTime => {
                            self.time_left += EXTRA_TIME_BONUS;
                            self.banner_msg =
                                format!("Bonus Pair! +{}s Extra Time!", EXTRA_TIME_BONUS as i32);
                            self.banner_timer = 3.0;
                        }
                        CardKind::Peek => {
                            self.peek_timer = PEEK_DURATION_SECS;
                            self.banner_msg = "Bonus Pair! Sneak Peek active for 2.5s!".to_owned();
                            self.banner_timer = 3.0;
                        }
                        CardKind::Standard(_) => {
                            self.banner_msg = format!(
                                "Nice Match! ({}/{})",
                                self.matched_pairs, TOTAL_PAIRS
                            );
                            self.banner_timer = 1.6;
                        }
                    }

                    if self.matched_pairs >= TOTAL_PAIRS {
                        self.status = PairsStatus::Won;
                    }
                } else {
                    // Mismatch: keep both visible briefly so the player can memorize them.
                    self.mismatch_hold = Some((first_idx, idx, MISMATCH_DELAY_SECS));
                }
            }
        }
    }

    /// Updates and renders Purble Pairs for one frame. Returns `true` to return to menu.
    pub fn update_and_draw(&mut self) -> bool {
        let dt = get_frame_time().min(0.05);
        self.update(dt);

        clear_background(Color::from_rgba(230, 246, 238, 255));

        if draw_top_bar(
            "Purble Pairs",
            "Flip cards to match all 18 pairs before time runs out!",
        ) {
            return true;
        }

        let sw = screen_width();
        let sh = screen_height();

        // --- HUD Strip ---
        let hud_y = 76.0;
        let hud_w = (sw - 48.0).min(780.0);
        let hud_x = (sw - hud_w) * 0.5;
        draw_rectangle(hud_x, hud_y, hud_w, 52.0, Color::from_rgba(255, 253, 248, 255));
        draw_rectangle_lines(hud_x, hud_y, hud_w, 52.0, 2.0, Color::from_rgba(72, 165, 125, 255));

        let time_color = if self.time_left <= 15.0 {
            Color::from_rgba(215, 55, 55, 255)
        } else {
            Color::from_rgba(40, 95, 70, 255)
        };
        let mins = (self.time_left as i32) / 60;
        let secs = (self.time_left as i32) % 60;
        draw_text(
            &format!("Time: {:02}:{:02}", mins, secs),
            hud_x + 18.0,
            hud_y + 33.0,
            24.0,
            time_color,
        );
        draw_text(
            &format!("Moves: {}", self.moves),
            hud_x + 190.0,
            hud_y + 33.0,
            24.0,
            Color::from_rgba(55, 70, 90, 255),
        );
        draw_text(
            &format!("Pairs: {}/{}", self.matched_pairs, TOTAL_PAIRS),
            hud_x + 350.0,
            hud_y + 33.0,
            24.0,
            Color::from_rgba(55, 125, 90, 255),
        );

        if draw_button(
            hud_x + hud_w - 132.0,
            hud_y + 8.0,
            116.0,
            36.0,
            "Restart",
            Color::from_rgba(68, 168, 124, 255),
            WHITE,
            18.0,
        ) {
            *self = PurblePairsGame::new();
            return false;
        }

        // Status banner / bonus toast.
        let banner_y = hud_y + 72.0;
        if self.banner_timer > 0.0 || self.peek_timer > 0.0 {
            let msg = if self.peek_timer > 0.0 {
                format!("PEEK ACTIVE! {:.1}s", self.peek_timer)
            } else {
                self.banner_msg.clone()
            };
            draw_centered_text(
                &msg,
                sw * 0.5,
                banner_y,
                19.0,
                Color::from_rgba(48, 118, 86, 255),
            );
        }

        // --- 6x6 Card Grid ---
        let grid_top = banner_y + 14.0;
        let avail_h = (sh - grid_top - 20.0).max(320.0);
        let avail_w = (sw - 48.0).max(320.0);
        let board_size = avail_h.min(avail_w).min(560.0);
        let gap = 8.0;
        let cell = (board_size - gap * (GRID_SIZE as f32 - 1.0)) / GRID_SIZE as f32;
        let grid_x = (sw - board_size) * 0.5;
        let grid_y = grid_top + (avail_h - board_size) * 0.5;

        let (mx, my) = mouse_position();
        let left_click = is_mouse_button_pressed(MouseButton::Left);

        for row in 0..GRID_SIZE {
            for col in 0..GRID_SIZE {
                let idx = row * GRID_SIZE + col;
                let cx = grid_x + col as f32 * (cell + gap);
                let cy = grid_y + row as f32 * (cell + gap);

                let hovered = point_in_rect(mx, my, cx, cy, cell, cell);
                if hovered && left_click {
                    self.handle_card_click(idx);
                }

                draw_card_tile(&self.cards[idx], cx, cy, cell, hovered);
            }
        }

        // --- Victory / Time's Up Modal ---
        if self.status != PairsStatus::Playing {
            draw_rectangle(0.0, 64.0, sw, sh - 64.0, Color::new(0.0, 0.0, 0.0, 0.45));

            let modal_w = 420.0;
            let modal_h = 240.0;
            let mx0 = (sw - modal_w) * 0.5;
            let my0 = (sh - modal_h) * 0.5 + 20.0;

            draw_rectangle(mx0, my0, modal_w, modal_h, Color::from_rgba(255, 252, 245, 255));
            draw_rectangle_lines(
                mx0,
                my0,
                modal_w,
                modal_h,
                4.0,
                Color::from_rgba(72, 165, 125, 255),
            );

            let (title, title_col) = match self.status {
                PairsStatus::Won => ("All Pairs Matched!", Color::from_rgba(44, 150, 88, 255)),
                PairsStatus::TimeUp => ("Time's Up!", Color::from_rgba(205, 65, 65, 255)),
                PairsStatus::Playing => ("", WHITE),
            };
            draw_centered_text(title, sw * 0.5, my0 + 54.0, 34.0, title_col);
            draw_centered_text(
                &format!("Pairs Matched: {} / {}", self.matched_pairs, TOTAL_PAIRS),
                sw * 0.5,
                my0 + 98.0,
                22.0,
                Color::from_rgba(60, 60, 80, 255),
            );
            draw_centered_text(
                &format!("Moves: {}   |   Time Left: {}s", self.moves, self.time_left as i32),
                sw * 0.5,
                my0 + 132.0,
                20.0,
                Color::from_rgba(80, 80, 100, 255),
            );

            if draw_button(
                mx0 + 110.0,
                my0 + 162.0,
                200.0,
                48.0,
                "Play Again",
                Color::from_rgba(72, 172, 126, 255),
                WHITE,
                22.0,
            ) {
                *self = PurblePairsGame::new();
            }
        }

        false
    }
}

/// Draws a single card with a 2D horizontal flip squeeze based on `card.flip_anim`.
fn draw_card_tile(card: &Card, x: f32, y: f32, size: f32, hovered: bool) {
    let scale_x = (card.flip_anim * 2.0 - 1.0).abs().max(0.06);
    let draw_w = size * scale_x;
    let draw_x = x + (size - draw_w) * 0.5;

    if card.flip_anim < 0.5 {
        // Card back.
        let back_col = if hovered {
            Color::from_rgba(78, 158, 126, 255)
        } else {
            Color::from_rgba(56, 136, 104, 255)
        };
        draw_rectangle(draw_x, y, draw_w, size, back_col);
        draw_rectangle_lines(draw_x, y, draw_w, size, 2.0, Color::from_rgba(32, 85, 64, 255));

        if scale_x > 0.35 {
            let pad = 7.0 * scale_x;
            draw_rectangle_lines(
                draw_x + pad,
                y + 7.0,
                (draw_w - pad * 2.0).max(2.0),
                size - 14.0,
                1.5,
                Color::from_rgba(180, 235, 210, 200),
            );
            draw_centered_text(
                "?",
                x + size * 0.5,
                y + size * 0.60,
                size * 0.38,
                Color::from_rgba(235, 255, 245, 230),
            );
        }
    } else {
        // Card front.
        let bg = if card.matched {
            Color::from_rgba(224, 248, 230, 255)
        } else {
            Color::from_rgba(255, 252, 244, 255)
        };
        let border = if card.matched {
            Color::from_rgba(74, 182, 110, 255)
        } else {
            Color::from_rgba(95, 90, 120, 255)
        };
        draw_rectangle(draw_x, y, draw_w, size, bg);
        draw_rectangle_lines(draw_x, y, draw_w, size, 2.5, border);

        if scale_x > 0.5 {
            draw_card_icon(card.kind, x + size * 0.5, y + size * 0.5, size * 0.34);
        }
    }
}

/// Draws a distinct procedural icon for each of the 18 card pairs.
fn draw_card_icon(kind: CardKind, cx: f32, cy: f32, r: f32) {
    match kind {
        CardKind::ExtraTime => {
            draw_circle(cx, cy - 3.0, r * 0.92, Color::from_rgba(252, 208, 68, 255));
            draw_circle(cx, cy - 3.0, r * 0.72, Color::from_rgba(255, 248, 220, 255));
            draw_circle_lines(cx, cy - 3.0, r * 0.92, 2.5, Color::from_rgba(145, 95, 15, 255));
            draw_line(cx, cy - 3.0, cx, cy - r * 0.55, 2.5, BLACK);
            draw_line(cx, cy - 3.0, cx + r * 0.4, cy - 3.0, 2.5, BLACK);
            draw_centered_text("+20s", cx, cy + r * 1.15, 13.0, Color::from_rgba(155, 90, 10, 255));
        }
        CardKind::Peek => {
            draw_ellipse(cx, cy - 4.0, r * 0.95, r * 0.55, 0.0, Color::from_rgba(160, 96, 228, 255));
            draw_circle(cx, cy - 4.0, r * 0.34, WHITE);
            draw_circle(cx, cy - 4.0, r * 0.17, Color::from_rgba(45, 25, 80, 255));
            draw_centered_text("PEEK", cx, cy + r * 1.15, 13.0, Color::from_rgba(115, 50, 175, 255));
        }
        CardKind::Standard(id) => match id {
            0 => {
                // Red Apple
                draw_circle(cx, cy + 2.0, r * 0.78, Color::from_rgba(225, 58, 62, 255));
                draw_line(cx, cy - r * 0.65, cx + 3.0, cy - r * 1.0, 2.5, BROWN);
                draw_ellipse(cx + r * 0.32, cy - r * 0.78, r * 0.28, r * 0.14, -0.4, GREEN);
            }
            1 => {
                // Blue Diamond
                draw_poly(cx, cy, 4, r * 0.92, 0.0, Color::from_rgba(58, 138, 238, 255));
                draw_poly_lines(cx, cy, 4, r * 0.92, 0.0, 2.0, Color::from_rgba(28, 72, 150, 255));
            }
            2 => {
                // Green Pine Tree
                draw_rectangle(cx - r * 0.16, cy + r * 0.42, r * 0.32, r * 0.45, Color::from_rgba(128, 78, 42, 255));
                draw_triangle(
                    Vec2::new(cx - r * 0.78, cy + r * 0.45),
                    Vec2::new(cx + r * 0.78, cy + r * 0.45),
                    Vec2::new(cx, cy - r * 0.85),
                    Color::from_rgba(52, 168, 86, 255),
                );
            }
            3 => {
                // Gold Star (pentagon + spokes look)
                draw_star(cx, cy, r * 0.95, r * 0.42, Color::from_rgba(245, 196, 40, 255));
            }
            4 => {
                // Purple Hexagon
                draw_poly(cx, cy, 6, r * 0.88, 0.0, Color::from_rgba(154, 82, 220, 255));
                draw_poly(cx, cy, 6, r * 0.48, 0.0, Color::from_rgba(218, 178, 250, 255));
            }
            5 => {
                // Orange Gift Box
                draw_rectangle(cx - r * 0.7, cy - r * 0.65, r * 1.4, r * 1.35, Color::from_rgba(242, 142, 48, 255));
                draw_rectangle(cx - r * 0.15, cy - r * 0.65, r * 0.3, r * 1.35, Color::from_rgba(255, 228, 95, 255));
                draw_rectangle(cx - r * 0.7, cy - r * 0.15, r * 1.4, r * 0.3, Color::from_rgba(255, 228, 95, 255));
            }
            6 => {
                // Pink Heart
                draw_heart(cx, cy, r * 0.85, Color::from_rgba(238, 88, 148, 255));
            }
            7 => {
                // Cyan Ring / Donut
                draw_circle(cx, cy, r * 0.85, Color::from_rgba(44, 188, 212, 255));
                draw_circle(cx, cy, r * 0.40, Color::from_rgba(255, 252, 244, 255));
            }
            8 => {
                // Lime 4-Leaf Clover
                let col = Color::from_rgba(88, 198, 68, 255);
                for (dx, dy) in [(-0.38, -0.38), (0.38, -0.38), (-0.38, 0.38), (0.38, 0.38)] {
                    draw_circle(cx + dx * r, cy + dy * r, r * 0.42, col);
                }
            }
            9 => {
                // Amber Sun
                let col = Color::from_rgba(248, 170, 32, 255);
                draw_circle(cx, cy, r * 0.52, col);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    draw_line(
                        cx + a.cos() * r * 0.62,
                        cy + a.sin() * r * 0.62,
                        cx + a.cos() * r * 0.94,
                        cy + a.sin() * r * 0.94,
                        3.0,
                        col,
                    );
                }
            }
            10 => {
                // Magenta Crown
                let col = Color::from_rgba(204, 58, 168, 255);
                draw_rectangle(cx - r * 0.75, cy + r * 0.1, r * 1.5, r * 0.55, col);
                for dx in [-0.5, 0.0, 0.5] {
                    draw_triangle(
                        Vec2::new(cx + (dx - 0.25) * r, cy + r * 0.15),
                        Vec2::new(cx + (dx + 0.25) * r, cy + r * 0.15),
                        Vec2::new(cx + dx * r, cy - r * 0.62),
                        col,
                    );
                }
            }
            11 => {
                // Coral Flower
                let petal_col = Color::from_rgba(245, 108, 96, 255);
                for i in 0..6 {
                    let a = i as f32 * std::f32::consts::PI / 3.0;
                    draw_circle(cx + a.cos() * r * 0.48, cy + a.sin() * r * 0.48, r * 0.34, petal_col);
                }
                draw_circle(cx, cy, r * 0.32, Color::from_rgba(255, 224, 72, 255));
            }
            12 => {
                // Indigo Bowtie
                let col = Color::from_rgba(78, 86, 198, 255);
                draw_triangle(
                    Vec2::new(cx - r * 0.85, cy - r * 0.6),
                    Vec2::new(cx - r * 0.85, cy + r * 0.6),
                    Vec2::new(cx, cy),
                    col,
                );
                draw_triangle(
                    Vec2::new(cx + r * 0.85, cy - r * 0.6),
                    Vec2::new(cx + r * 0.85, cy + r * 0.6),
                    Vec2::new(cx, cy),
                    col,
                );
                draw_circle(cx, cy, r * 0.2, Color::from_rgba(180, 190, 255, 255));
            }
            13 => {
                // Cupcake
                draw_rectangle(cx - r * 0.5, cy + r * 0.1, r, r * 0.65, Color::from_rgba(62, 166, 166, 255));
                draw_circle(cx, cy - r * 0.05, r * 0.58, Color::from_rgba(255, 148, 192, 255));
                draw_circle(cx, cy - r * 0.68, r * 0.22, Color::from_rgba(220, 42, 58, 255));
            }
            14 => {
                // Teal Plus / Medical Cross
                let col = Color::from_rgba(38, 152, 142, 255);
                draw_rectangle(cx - r * 0.26, cy - r * 0.8, r * 0.52, r * 1.6, col);
                draw_rectangle(cx - r * 0.8, cy - r * 0.26, r * 1.6, r * 0.52, col);
            }
            _ => {
                // Sky Kite
                let col = Color::from_rgba(68, 178, 232, 255);
                draw_triangle(
                    Vec2::new(cx, cy - r * 0.85),
                    Vec2::new(cx - r * 0.65, cy - r * 0.05),
                    Vec2::new(cx + r * 0.65, cy - r * 0.05),
                    col,
                );
                draw_triangle(
                    Vec2::new(cx, cy + r * 0.78),
                    Vec2::new(cx - r * 0.65, cy - r * 0.05),
                    Vec2::new(cx + r * 0.65, cy - r * 0.05),
                    Color::from_rgba(45, 142, 205, 255),
                );
                draw_line(cx, cy + r * 0.78, cx + r * 0.35, cy + r * 1.02, 2.0, RED);
            }
        },
    }
}

fn draw_star(cx: f32, cy: f32, outer_r: f32, inner_r: f32, color: Color) {
    let center = Vec2::new(cx, cy);
    let points = 10;
    let mut verts = Vec::with_capacity(points);
    for i in 0..points {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rad = if i % 2 == 0 { outer_r } else { inner_r };
        verts.push(Vec2::new(cx + angle.cos() * rad, cy + angle.sin() * rad));
    }
    for i in 0..points {
        draw_triangle(center, verts[i], verts[(i + 1) % points], color);
    }
}

fn draw_heart(cx: f32, cy: f32, size: f32, color: Color) {
    let r = size * 0.42;
    draw_circle(cx - r * 0.82, cy - r * 0.35, r, color);
    draw_circle(cx + r * 0.82, cy - r * 0.35, r, color);
    draw_triangle(
        Vec2::new(cx - r * 1.72, cy - r * 0.1),
        Vec2::new(cx + r * 1.72, cy - r * 0.1),
        Vec2::new(cx, cy + size * 0.95),
        color,
    );
}
