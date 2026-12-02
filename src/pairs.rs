use ::rand::seq::SliceRandom;
use ::rand::Rng;
use macroquad::prelude::*;

use crate::{
    draw_button, draw_centered_text, draw_rounded_panel, draw_rounded_rect,
    draw_rounded_rect_lines, draw_top_bar, draw_wood_surface, point_in_rect, Difficulty,
};

const EXTRA_TIME_BONUS: f32 = 20.0;
const PEEK_DURATION_SECS: f32 = 2.5;
const MISMATCH_DELAY_SECS: f32 = 0.72;

/// Identifies each pair on the board: up to 22 multi-shape icon pairs plus 2 bonus pairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardKind {
    Standard(u8),
    ExtraTime,
    Peek,
}

/// Represents a single card tile in the memory grid.
#[derive(Debug, Clone, Copy)]
pub struct Card {
    pub kind: CardKind,
    pub face_up: bool,
    pub matched: bool,
    /// Animation progress in `[0.0, 1.0]` (`0.0` = face-down, `1.0` = face-up).
    pub flip_anim: f32,
}

/// Sparkle particle emitted when two cards match.
#[derive(Debug, Clone, Copy)]
struct Sparkle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    size: f32,
    color: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairsStatus {
    Playing,
    Won,
    TimeUp,
}

/// Owns all state for a round of Purble Pairs.
pub struct PurblePairsGame {
    difficulty: Difficulty,
    cols: usize,
    rows: usize,
    total_pairs: usize,
    cards: Vec<Card>,
    card_centers: Vec<(f32, f32)>,
    sparkles: Vec<Sparkle>,
    first_pick: Option<usize>,
    mismatch_hold: Option<(usize, usize, f32)>,
    moves: u32,
    matched_pairs: usize,
    time_left: f32,
    peek_timer: f32,
    banner_msg: String,
    status: PairsStatus,
}

impl PurblePairsGame {
    /// Builds and shuffles a deck scaled by `difficulty`:
    /// - Beginner: 4x4 (8 pairs, 100s)
    /// - Intermediate: 6x6 (18 pairs, 135s)
    /// - Advanced: 8x6 (24 pairs, 165s)
    pub fn new(difficulty: Difficulty) -> Self {
        let (cols, rows, start_time) = match difficulty {
            Difficulty::Beginner => (4, 4, 100.0),
            Difficulty::Intermediate => (6, 6, 135.0),
            Difficulty::Advanced => (8, 6, 165.0),
        };
        let total_cards = cols * rows;
        let total_pairs = total_cards / 2;
        let standard_pairs = total_pairs - 2;

        let mut deck_kinds = Vec::with_capacity(total_cards);
        for id in 0..standard_pairs as u8 {
            deck_kinds.push(CardKind::Standard(id));
            deck_kinds.push(CardKind::Standard(id));
        }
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
            difficulty,
            cols,
            rows,
            total_pairs,
            cards,
            card_centers: vec![(0.0, 0.0); total_cards],
            sparkles: Vec::new(),
            first_pick: None,
            mismatch_hold: None,
            moves: 0,
            matched_pairs: 0,
            time_left: start_time,
            peek_timer: 0.0,
            banner_msg: format!(
                "Match all {} pairs! Find Clock (+20s) & Crystal Eye (2.5s Peek)!",
                total_pairs
            ),
            status: PairsStatus::Playing,
        }
    }

    fn spawn_sparkles(&mut self, cx: f32, cy: f32) {
        let mut rng = crate::make_rng();
        let palette = [
            Color::from_rgba(255, 224, 72, 255),
            Color::from_rgba(120, 238, 172, 255),
            Color::from_rgba(255, 148, 206, 255),
            Color::from_rgba(130, 212, 255, 255),
        ];

        for _ in 0..14 {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let speed = rng.gen_range(45.0..150.0);
            let max_life = rng.gen_range(0.45..0.85);
            self.sparkles.push(Sparkle {
                x: cx,
                y: cy,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed - 25.0,
                life: max_life,
                max_life,
                size: rng.gen_range(4.0..8.5),
                color: palette[rng.gen_range(0..palette.len())],
            });
        }
    }

    fn update(&mut self, dt: f32) {
        // Animate card flips smoothly.
        let peeking = self.peek_timer > 0.0;
        for card in &mut self.cards {
            let target = if card.matched || card.face_up || peeking {
                1.0
            } else {
                0.0
            };
            let speed = 9.0 * dt;
            if card.flip_anim < target {
                card.flip_anim = (card.flip_anim + speed).min(target);
            } else if card.flip_anim > target {
                card.flip_anim = (card.flip_anim - speed).max(target);
            }
        }

        // Update sparkle particles.
        for s in &mut self.sparkles {
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy += 120.0 * dt;
            s.life -= dt;
        }
        self.sparkles.retain(|s| s.life > 0.0);

        if self.status != PairsStatus::Playing {
            return;
        }

        self.time_left = (self.time_left - dt).max(0.0);
        if self.time_left <= 0.0 {
            self.status = PairsStatus::TimeUp;
            return;
        }

        if self.peek_timer > 0.0 {
            self.peek_timer = (self.peek_timer - dt).max(0.0);
        }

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
                    self.cards[first_idx].matched = true;
                    self.cards[idx].matched = true;
                    self.matched_pairs += 1;

                    let (ax, ay) = self.card_centers[first_idx];
                    let (bx, by) = self.card_centers[idx];
                    self.spawn_sparkles(ax, ay);
                    self.spawn_sparkles(bx, by);

                    match self.cards[idx].kind {
                        CardKind::ExtraTime => {
                            self.time_left += EXTRA_TIME_BONUS;
                            self.banner_msg = format!(
                                "Bonus Pair! +{}s Extra Time added!",
                                EXTRA_TIME_BONUS as i32
                            );
                        }
                        CardKind::Peek => {
                            self.peek_timer = PEEK_DURATION_SECS;
                            self.banner_msg =
                                "Bonus Pair! Sneak Peek revealing all cards!".to_owned();
                        }
                        CardKind::Standard(_) => {
                            self.banner_msg = format!(
                                "Sparkling Match! {} of {} pairs found!",
                                self.matched_pairs, self.total_pairs
                            );
                        }
                    }

                    if self.matched_pairs >= self.total_pairs {
                        self.status = PairsStatus::Won;
                    }
                } else {
                    self.mismatch_hold = Some((first_idx, idx, MISMATCH_DELAY_SECS));
                    self.banner_msg = "Not a match — remember those spots!".to_owned();
                }
            }
        }
    }

    /// Updates and renders Purble Pairs for one frame. Returns `true` to return to menu.
    pub fn update_and_draw(&mut self) -> bool {
        let dt = get_frame_time().min(0.05);
        self.update(dt);

        let sw = screen_width();
        let sh = screen_height();

        // Warm cottage wood-grain tabletop background.
        draw_wood_surface(
            0.0,
            64.0,
            sw,
            sh - 64.0,
            Color::from_rgba(196, 146, 98, 255),
            Color::from_rgba(166, 118, 74, 255),
        );

        if draw_top_bar(
            "Purble Pairs",
            "Flip beveled cards to match every pair before time runs out!",
            self.difficulty,
        ) {
            return true;
        }

        // Compute grid dimensions first so the playmat and HUD align harmoniously.
        let hud_y = 74.0;
        let banner_y = 134.0;
        let grid_top = 172.0;
        let gap = if self.cols >= 8 { 7.0 } else { 9.0 };
        let avail_h = (sh - grid_top - 22.0).max(280.0);
        let avail_w = (sw - 72.0).max(320.0);
        let cell_by_h = (avail_h - gap * (self.rows as f32 - 1.0)) / self.rows as f32;
        let cell_by_w = (avail_w - gap * (self.cols as f32 - 1.0)) / self.cols as f32;
        let cell = cell_by_h.min(cell_by_w).min(106.0);

        let board_w = cell * self.cols as f32 + gap * (self.cols as f32 - 1.0);
        let board_h = cell * self.rows as f32 + gap * (self.rows as f32 - 1.0);
        let grid_x = (sw - board_w) * 0.5;
        let grid_y = grid_top + (avail_h - board_h) * 0.5;

        // --- HUD Bar aligned neatly above the playmat ---
        let hud_w = board_w.max(540.0).min(sw - 36.0);
        let hud_x = (sw - hud_w) * 0.5;
        draw_rounded_panel(
            hud_x,
            hud_y,
            hud_w,
            52.0,
            14.0,
            Color::from_rgba(255, 251, 242, 255),
            Color::from_rgba(68, 148, 112, 255),
            2.5,
        );

        let time_color = if self.time_left <= 15.0 {
            Color::from_rgba(212, 52, 52, 255)
        } else {
            Color::from_rgba(38, 102, 74, 255)
        };
        let mins = (self.time_left as i32) / 60;
        let secs = (self.time_left as i32) % 60;
        draw_text(
            &format!("Time: {:02}:{:02}", mins, secs),
            hud_x + 18.0,
            hud_y + 33.0,
            22.0,
            time_color,
        );
        draw_text(
            &format!("Moves: {}", self.moves),
            hud_x + hud_w * 0.31,
            hud_y + 33.0,
            22.0,
            Color::from_rgba(55, 68, 92, 255),
        );
        draw_text(
            &format!("Pairs: {}/{}", self.matched_pairs, self.total_pairs),
            hud_x + hud_w * 0.54,
            hud_y + 33.0,
            22.0,
            Color::from_rgba(48, 128, 86, 255),
        );

        if draw_button(
            hud_x + hud_w - 126.0,
            hud_y + 8.0,
            112.0,
            36.0,
            "Restart",
            Color::from_rgba(64, 168, 122, 255),
            WHITE,
            17.0,
        ) {
            *self = PurblePairsGame::new(self.difficulty);
            return false;
        }

        // Persistent status pill so layout never shifts or leaves blank holes.
        let status_w = hud_w;
        draw_rounded_rect(
            hud_x,
            banner_y,
            status_w,
            28.0,
            10.0,
            if self.peek_timer > 0.0 {
                Color::from_rgba(148, 86, 212, 235)
            } else {
                Color::from_rgba(36, 94, 68, 220)
            },
        );
        let status_text = if self.peek_timer > 0.0 {
            format!("SNEAK PEEK ACTIVE! ({:.1}s remaining)", self.peek_timer)
        } else {
            self.banner_msg.clone()
        };
        draw_centered_text(&status_text, sw * 0.5, banner_y + 19.0, 16.0, WHITE);

        // --- Cozy Green Felt Playmat Framing the Grid ---
        let mat_pad = 14.0;
        draw_rounded_panel(
            grid_x - mat_pad,
            grid_y - mat_pad,
            board_w + mat_pad * 2.0,
            board_h + mat_pad * 2.0,
            18.0,
            Color::from_rgba(44, 118, 86, 255),
            Color::from_rgba(242, 206, 120, 255),
            3.0,
        );
        draw_rounded_rect_lines(
            grid_x - mat_pad + 6.0,
            grid_y - mat_pad + 6.0,
            board_w + mat_pad * 2.0 - 12.0,
            board_h + mat_pad * 2.0 - 12.0,
            14.0,
            1.5,
            Color::new(1.0, 1.0, 1.0, 0.2),
        );

        let (mx, my) = mouse_position();
        let left_click = is_mouse_button_pressed(MouseButton::Left);

        for row in 0..self.rows {
            for col in 0..self.cols {
                let idx = row * self.cols + col;
                let cx = grid_x + col as f32 * (cell + gap);
                let cy = grid_y + row as f32 * (cell + gap);
                self.card_centers[idx] = (cx + cell * 0.5, cy + cell * 0.5);

                let hovered = point_in_rect(mx, my, cx, cy, cell, cell);
                if hovered && left_click {
                    self.handle_card_click(idx);
                }

                draw_card_tile(&self.cards[idx], cx, cy, cell, hovered);
            }
        }

        // --- Render Sparkle Particles on Top of Cards ---
        for s in &self.sparkles {
            let alpha = (s.life / s.max_life).clamp(0.0, 1.0);
            let col = Color::new(s.color.r, s.color.g, s.color.b, alpha);
            let r = s.size * (0.5 + 0.5 * alpha);
            draw_line(s.x - r, s.y, s.x + r, s.y, 2.2, col);
            draw_line(s.x, s.y - r, s.x, s.y + r, 2.2, col);
            draw_circle(s.x, s.y, r * 0.35, Color::new(1.0, 1.0, 1.0, alpha));
        }

        // --- Victory / Time's Up Modal ---
        if self.status != PairsStatus::Playing {
            draw_rectangle(0.0, 64.0, sw, sh - 64.0, Color::new(0.0, 0.0, 0.0, 0.48));

            let modal_w = 430.0;
            let modal_h = 246.0;
            let mx0 = (sw - modal_w) * 0.5;
            let my0 = (sh - modal_h) * 0.5 + 20.0;

            draw_rounded_panel(
                mx0,
                my0,
                modal_w,
                modal_h,
                20.0,
                Color::from_rgba(255, 252, 245, 255),
                Color::from_rgba(68, 165, 122, 255),
                4.0,
            );

            let (title, title_col) = match self.status {
                PairsStatus::Won => ("All Pairs Matched!", Color::from_rgba(44, 152, 86, 255)),
                PairsStatus::TimeUp => ("Time's Up!", Color::from_rgba(205, 62, 62, 255)),
                PairsStatus::Playing => ("", WHITE),
            };
            draw_centered_text(title, sw * 0.5, my0 + 54.0, 34.0, title_col);
            draw_centered_text(
                &format!("Pairs Matched: {} / {}", self.matched_pairs, self.total_pairs),
                sw * 0.5,
                my0 + 98.0,
                22.0,
                Color::from_rgba(60, 58, 82, 255),
            );
            draw_centered_text(
                &format!("Moves: {}   |   Time Left: {}s", self.moves, self.time_left as i32),
                sw * 0.5,
                my0 + 132.0,
                20.0,
                Color::from_rgba(82, 78, 102, 255),
            );

            if draw_button(
                mx0 + 115.0,
                my0 + 164.0,
                200.0,
                48.0,
                "Play Again",
                Color::from_rgba(68, 172, 124, 255),
                WHITE,
                22.0,
            ) {
                *self = PurblePairsGame::new(self.difficulty);
            }
        }

        false
    }
}

/// Draws a glossy, beveled playing card with decorative back pattern and horizontal flip scale.
fn draw_card_tile(card: &Card, x: f32, y: f32, size: f32, hovered: bool) {
    let scale_x = (card.flip_anim * 2.0 - 1.0).abs().max(0.06);
    let draw_w = size * scale_x;
    let draw_x = x + (size - draw_w) * 0.5;
    let lift = if hovered && !card.matched && !card.face_up {
        -2.5
    } else {
        0.0
    };
    let cy = y + lift;
    let r = (size * 0.14).clamp(6.0, 12.0) * scale_x;

    // Soft card drop shadow.
    draw_rounded_rect(
        draw_x + 2.5,
        cy + 4.0,
        draw_w,
        size,
        r,
        Color::new(0.0, 0.0, 0.0, 0.25),
    );

    if card.flip_anim < 0.5 {
        // Beveled, patterned card back.
        let outer = if hovered {
            Color::from_rgba(74, 152, 214, 255)
        } else {
            Color::from_rgba(52, 124, 186, 255)
        };
        let inner = if hovered {
            Color::from_rgba(94, 172, 232, 255)
        } else {
            Color::from_rgba(68, 142, 206, 255)
        };

        draw_rounded_rect(draw_x, cy, draw_w, size, r, outer);
        // Glossy top bevel.
        draw_rounded_rect(
            draw_x + 2.0 * scale_x,
            cy + 2.0,
            (draw_w - 4.0 * scale_x).max(2.0),
            size * 0.45,
            (r * 0.8).max(2.0),
            Color::new(1.0, 1.0, 1.0, 0.18),
        );
        draw_rounded_rect_lines(draw_x, cy, draw_w, size, r, 2.0, Color::from_rgba(24, 62, 108, 255));

        if scale_x > 0.35 {
            let pad = 6.0 * scale_x;
            draw_rounded_rect(
                draw_x + pad,
                cy + 6.0,
                (draw_w - pad * 2.0).max(2.0),
                size - 12.0,
                (r * 0.65).max(2.0),
                inner,
            );
            draw_rounded_rect_lines(
                draw_x + pad,
                cy + 6.0,
                (draw_w - pad * 2.0).max(2.0),
                size - 12.0,
                (r * 0.65).max(2.0),
                1.5,
                Color::from_rgba(245, 224, 148, 220),
            );

            // Decorative diamond medallion in the center of the card back.
            let mcx = x + size * 0.5;
            let mcy = cy + size * 0.5;
            draw_poly(
                mcx,
                mcy,
                4,
                size * 0.24 * scale_x,
                0.0,
                Color::from_rgba(248, 212, 106, 225),
            );
            draw_circle(mcx, mcy, size * 0.08 * scale_x, Color::from_rgba(52, 124, 186, 255));
        }
    } else {
        // Glossy beveled card front.
        let bg = if card.matched {
            Color::from_rgba(230, 252, 236, 255)
        } else {
            Color::from_rgba(255, 252, 245, 255)
        };
        let border = if card.matched {
            Color::from_rgba(64, 184, 102, 255)
        } else {
            Color::from_rgba(92, 82, 122, 255)
        };

        draw_rounded_rect(draw_x, cy, draw_w, size, r, bg);
        // Glossy white top highlight bevel.
        draw_rounded_rect(
            draw_x + 3.0 * scale_x,
            cy + 3.0,
            (draw_w - 6.0 * scale_x).max(2.0),
            size * 0.38,
            (r * 0.7).max(2.0),
            Color::new(1.0, 1.0, 1.0, 0.45),
        );
        draw_rounded_rect_lines(draw_x, cy, draw_w, size, r, 2.4, border);

        if scale_x > 0.5 {
            draw_card_icon(card.kind, x + size * 0.5, cy + size * 0.5, size * 0.34);
        }
    }
}

/// Draws rich multi-shape procedural icons for all 24 pairs (22 standard + 2 bonus).
fn draw_card_icon(kind: CardKind, cx: f32, cy: f32, r: f32) {
    let outline = Color::from_rgba(48, 38, 66, 255);

    match kind {
        CardKind::ExtraTime => {
            // Ornate Golden Pocket Watch
            draw_circle(cx, cy - r * 0.92, r * 0.22, Color::from_rgba(238, 178, 36, 255));
            draw_circle_lines(cx, cy - r * 0.92, r * 0.22, 2.0, outline);
            draw_circle(cx, cy - 2.0, r * 0.88, Color::from_rgba(248, 198, 54, 255));
            draw_circle(cx, cy - 2.0, r * 0.68, Color::from_rgba(255, 250, 228, 255));
            draw_circle_lines(cx, cy - 2.0, r * 0.88, 2.2, outline);
            draw_line(cx, cy - 2.0, cx, cy - r * 0.52, 2.4, outline);
            draw_line(cx, cy - 2.0, cx + r * 0.4, cy - 2.0, 2.4, outline);
            draw_centered_text("+20s", cx, cy + r * 1.15, 13.0, Color::from_rgba(148, 86, 12, 255));
        }
        CardKind::Peek => {
            // Mystic Crystal Eye
            draw_ellipse(cx, cy - 3.0, r * 0.96, r * 0.58, 0.0, Color::from_rgba(156, 86, 228, 255));
            draw_ellipse_lines(cx, cy - 3.0, r * 0.96, r * 0.58, 0.0, 2.0, outline);
            draw_circle(cx, cy - 3.0, r * 0.38, WHITE);
            draw_circle(cx, cy - 3.0, r * 0.22, Color::from_rgba(72, 168, 245, 255));
            draw_circle(cx, cy - 3.0, r * 0.11, outline);
            draw_centered_text("PEEK", cx, cy + r * 1.15, 13.0, Color::from_rgba(112, 42, 172, 255));
        }
        CardKind::Standard(id) => match id {
            0 => {
                // Layered Cake
                draw_rectangle(cx - r * 0.8, cy + r * 0.52, r * 1.6, r * 0.2, Color::from_rgba(182, 190, 206, 255));
                draw_rectangle(cx - r * 0.64, cy + r * 0.02, r * 1.28, r * 0.5, Color::from_rgba(128, 74, 48, 255));
                draw_rounded_rect(cx - r * 0.68, cy - r * 0.24, r * 1.36, r * 0.34, r * 0.14, Color::from_rgba(255, 142, 188, 255));
                draw_circle(cx, cy - r * 0.44, r * 0.22, Color::from_rgba(222, 34, 48, 255));
                draw_line(cx, cy - r * 0.64, cx + r * 0.16, cy - r * 0.88, 2.0, Color::from_rgba(64, 148, 52, 255));
            }
            1 => {
                // 4-Leaf Clover
                let col = Color::from_rgba(62, 186, 78, 255);
                draw_line(cx, cy + r * 0.15, cx + r * 0.12, cy + r * 0.92, 3.0, Color::from_rgba(42, 134, 52, 255));
                for (dx, dy) in [(-0.36, -0.36), (0.36, -0.36), (-0.36, 0.32), (0.36, 0.32)] {
                    draw_circle(cx + dx * r, cy + dy * r, r * 0.40, col);
                    draw_circle_lines(cx + dx * r, cy + dy * r, r * 0.40, 1.5, Color::from_rgba(32, 112, 44, 255));
                }
                draw_circle(cx, cy - r * 0.02, r * 0.18, Color::from_rgba(132, 224, 128, 255));
            }
            2 => {
                // Golden Crown with Jewels
                let gold = Color::from_rgba(246, 196, 42, 255);
                draw_rectangle(cx - r * 0.78, cy + r * 0.12, r * 1.56, r * 0.56, gold);
                for dx in [-0.52, 0.0, 0.52] {
                    draw_triangle(
                        Vec2::new(cx + (dx - 0.26) * r, cy + r * 0.15),
                        Vec2::new(cx + (dx + 0.26) * r, cy + r * 0.15),
                        Vec2::new(cx + dx * r, cy - r * 0.62),
                        gold,
                    );
                    draw_circle(cx + dx * r, cy - r * 0.62, r * 0.12, Color::from_rgba(255, 240, 150, 255));
                }
                draw_circle(cx - r * 0.42, cy + r * 0.38, r * 0.14, Color::from_rgba(66, 148, 238, 255));
                draw_circle(cx, cy + r * 0.38, r * 0.16, Color::from_rgba(226, 52, 62, 255));
                draw_circle(cx + r * 0.42, cy + r * 0.38, r * 0.14, Color::from_rgba(64, 186, 98, 255));
            }
            3 => {
                // Faceted Emerald Gem
                draw_poly(cx, cy, 6, r * 0.90, 0.0, Color::from_rgba(44, 184, 128, 255));
                draw_poly(cx, cy, 6, r * 0.56, 0.0, Color::from_rgba(116, 232, 178, 255));
                draw_poly_lines(cx, cy, 6, r * 0.90, 0.0, 2.0, Color::from_rgba(20, 98, 64, 255));
                draw_circle(cx - r * 0.25, cy - r * 0.28, r * 0.15, Color::new(1.0, 1.0, 1.0, 0.65));
            }
            4 => {
                // Magic Potion Flask
                draw_rectangle(cx - r * 0.22, cy - r * 0.85, r * 0.44, r * 0.24, Color::from_rgba(168, 112, 68, 255));
                draw_rectangle(cx - r * 0.18, cy - r * 0.62, r * 0.36, r * 0.34, Color::from_rgba(212, 236, 252, 255));
                draw_circle(cx, cy + r * 0.22, r * 0.66, Color::from_rgba(212, 236, 252, 255));
                draw_circle(cx, cy + r * 0.26, r * 0.54, Color::from_rgba(138, 76, 232, 255));
                draw_circle(cx - r * 0.18, cy + r * 0.08, r * 0.12, Color::new(1.0, 1.0, 1.0, 0.65));
                draw_circle_lines(cx, cy + r * 0.22, r * 0.66, 2.0, outline);
            }
            5 => {
                // Layered Golden Star
                draw_star(cx, cy, r * 0.96, r * 0.44, Color::from_rgba(248, 194, 38, 255));
                draw_star(cx, cy, r * 0.52, r * 0.24, Color::from_rgba(255, 236, 130, 255));
            }
            6 => {
                // Shiny Red Apple
                draw_circle(cx, cy + r * 0.1, r * 0.76, Color::from_rgba(226, 54, 58, 255));
                draw_circle(cx - r * 0.26, cy - r * 0.14, r * 0.2, Color::new(1.0, 1.0, 1.0, 0.38));
                draw_circle_lines(cx, cy + r * 0.1, r * 0.76, 1.8, Color::from_rgba(132, 24, 28, 255));
                draw_line(cx, cy - r * 0.6, cx + r * 0.1, cy - r * 0.95, 2.5, BROWN);
                draw_ellipse(cx + r * 0.32, cy - r * 0.72, r * 0.28, r * 0.14, -0.4, Color::from_rgba(68, 182, 82, 255));
            }
            7 => {
                // Crescent Moon & Twinkle Star
                draw_circle(cx - r * 0.08, cy, r * 0.78, Color::from_rgba(248, 206, 62, 255));
                draw_circle(cx + r * 0.26, cy - r * 0.14, r * 0.64, Color::from_rgba(255, 252, 245, 255));
                draw_star(cx + r * 0.45, cy - r * 0.45, r * 0.24, r * 0.10, Color::from_rgba(248, 194, 42, 255));
            }
            8 => {
                // Shaded Ruby Heart
                draw_heart(cx, cy, r * 0.88, Color::from_rgba(232, 56, 112, 255));
                draw_circle(cx - r * 0.3, cy - r * 0.34, r * 0.16, Color::new(1.0, 1.0, 1.0, 0.48));
            }
            9 => {
                // Wrapped Gift Box with Bow
                draw_rounded_rect(cx - r * 0.68, cy - r * 0.48, r * 1.36, r * 1.18, r * 0.12, Color::from_rgba(238, 128, 48, 255));
                draw_rectangle(cx - r * 0.14, cy - r * 0.48, r * 0.28, r * 1.18, Color::from_rgba(255, 224, 82, 255));
                draw_rectangle(cx - r * 0.68, cy - r * 0.06, r * 1.36, r * 0.26, Color::from_rgba(255, 224, 82, 255));
                draw_circle(cx - r * 0.22, cy - r * 0.62, r * 0.22, Color::from_rgba(255, 212, 58, 255));
                draw_circle(cx + r * 0.22, cy - r * 0.62, r * 0.22, Color::from_rgba(255, 212, 58, 255));
            }
            10 => {
                // Sunburst
                let col = Color::from_rgba(248, 166, 28, 255);
                for i in 0..8 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_4;
                    draw_line(
                        cx + a.cos() * r * 0.54,
                        cy + a.sin() * r * 0.54,
                        cx + a.cos() * r * 0.94,
                        cy + a.sin() * r * 0.94,
                        3.2,
                        col,
                    );
                }
                draw_circle(cx, cy, r * 0.52, Color::from_rgba(255, 214, 62, 255));
                draw_circle_lines(cx, cy, r * 0.52, 1.8, col);
            }
            11 => {
                // Spring Flower
                let petal = Color::from_rgba(246, 102, 128, 255);
                for i in 0..6 {
                    let a = i as f32 * std::f32::consts::PI / 3.0;
                    draw_circle(cx + a.cos() * r * 0.48, cy + a.sin() * r * 0.48, r * 0.34, petal);
                }
                draw_circle(cx, cy, r * 0.34, Color::from_rgba(255, 220, 64, 255));
                draw_circle_lines(cx, cy, r * 0.34, 1.5, Color::from_rgba(192, 142, 24, 255));
            }
            12 => {
                // Swirl Cupcake
                draw_rectangle(cx - r * 0.52, cy + r * 0.08, r * 1.04, r * 0.68, Color::from_rgba(68, 168, 176, 255));
                draw_circle(cx - r * 0.24, cy, r * 0.36, Color::from_rgba(255, 148, 194, 255));
                draw_circle(cx + r * 0.24, cy, r * 0.36, Color::from_rgba(255, 148, 194, 255));
                draw_circle(cx, cy - r * 0.28, r * 0.42, Color::from_rgba(255, 168, 208, 255));
                draw_circle(cx, cy - r * 0.72, r * 0.20, Color::from_rgba(222, 38, 54, 255));
            }
            13 => {
                // Tiered Pine Tree
                draw_rectangle(cx - r * 0.16, cy + r * 0.45, r * 0.32, r * 0.44, Color::from_rgba(126, 76, 42, 255));
                draw_triangle(
                    Vec2::new(cx - r * 0.78, cy + r * 0.48),
                    Vec2::new(cx + r * 0.78, cy + r * 0.48),
                    Vec2::new(cx, cy - r * 0.24),
                    Color::from_rgba(44, 154, 74, 255),
                );
                draw_triangle(
                    Vec2::new(cx - r * 0.58, cy - r * 0.02),
                    Vec2::new(cx + r * 0.58, cy - r * 0.02),
                    Vec2::new(cx, cy - r * 0.82),
                    Color::from_rgba(62, 184, 92, 255),
                );
                draw_star(cx, cy - r * 0.82, r * 0.20, r * 0.09, GOLD);
            }
            14 => {
                // Butterfly
                let w1 = Color::from_rgba(154, 94, 232, 255);
                let w2 = Color::from_rgba(246, 148, 86, 255);
                draw_circle(cx - r * 0.42, cy - r * 0.26, r * 0.40, w1);
                draw_circle(cx + r * 0.42, cy - r * 0.26, r * 0.40, w1);
                draw_circle(cx - r * 0.34, cy + r * 0.28, r * 0.30, w2);
                draw_circle(cx + r * 0.34, cy + r * 0.28, r * 0.30, w2);
                draw_ellipse(cx, cy, r * 0.14, r * 0.62, 0.0, outline);
            }
            15 => {
                // Golden Bell
                let gold = Color::from_rgba(246, 192, 46, 255);
                draw_circle(cx, cy - r * 0.15, r * 0.56, gold);
                draw_rectangle(cx - r * 0.56, cy - r * 0.15, r * 1.12, r * 0.58, gold);
                draw_rounded_rect(cx - r * 0.72, cy + r * 0.34, r * 1.44, r * 0.22, r * 0.1, Color::from_rgba(214, 154, 24, 255));
                draw_circle(cx, cy + r * 0.62, r * 0.18, Color::from_rgba(180, 120, 20, 255));
            }
            16 => {
                // Sailboat
                draw_triangle(
                    Vec2::new(cx - r * 0.04, cy - r * 0.82),
                    Vec2::new(cx - r * 0.04, cy + r * 0.24),
                    Vec2::new(cx + r * 0.66, cy + r * 0.24),
                    Color::from_rgba(246, 108, 92, 255),
                );
                draw_triangle(
                    Vec2::new(cx - r * 0.12, cy - r * 0.58),
                    Vec2::new(cx - r * 0.12, cy + r * 0.24),
                    Vec2::new(cx - r * 0.62, cy + r * 0.24),
                    Color::from_rgba(116, 198, 248, 255),
                );
                draw_rectangle(cx - r * 0.72, cy + r * 0.30, r * 1.44, r * 0.34, Color::from_rgba(138, 82, 48, 255));
                draw_line(cx - r * 0.85, cy + r * 0.72, cx + r * 0.85, cy + r * 0.72, 2.5, Color::from_rgba(52, 148, 224, 255));
            }
            17 => {
                // Acorn
                draw_ellipse(cx, cy + r * 0.18, r * 0.52, r * 0.58, 0.0, Color::from_rgba(196, 134, 72, 255));
                draw_ellipse(cx, cy - r * 0.26, r * 0.66, r * 0.32, 0.0, Color::from_rgba(116, 68, 38, 255));
                draw_line(cx, cy - r * 0.56, cx + r * 0.12, cy - r * 0.84, 3.0, Color::from_rgba(92, 52, 28, 255));
            }
            18 => {
                // Red Mushroom
                draw_rounded_rect(cx - r * 0.26, cy, r * 0.52, r * 0.76, r * 0.12, Color::from_rgba(244, 232, 206, 255));
                draw_ellipse(cx, cy - r * 0.08, r * 0.78, r * 0.52, 0.0, Color::from_rgba(224, 58, 62, 255));
                draw_circle(cx - r * 0.34, cy - r * 0.16, r * 0.14, WHITE);
                draw_circle(cx + r * 0.26, cy - r * 0.24, r * 0.12, WHITE);
                draw_circle(cx, cy + r * 0.02, r * 0.11, WHITE);
            }
            19 => {
                // Cocoa Mug
                draw_circle_lines(cx + r * 0.56, cy + r * 0.14, r * 0.28, 3.0, Color::from_rgba(78, 142, 218, 255));
                draw_rounded_rect(cx - r * 0.56, cy - r * 0.26, r * 1.08, r * 0.94, r * 0.16, Color::from_rgba(78, 142, 218, 255));
                draw_ellipse(cx - r * 0.02, cy - r * 0.22, r * 0.44, r * 0.16, 0.0, Color::from_rgba(104, 58, 34, 255));
                draw_circle(cx - r * 0.12, cy - r * 0.24, r * 0.12, WHITE);
            }
            20 => {
                // Ice Cream Cone
                draw_triangle(
                    Vec2::new(cx - r * 0.48, cy - r * 0.04),
                    Vec2::new(cx + r * 0.48, cy - r * 0.04),
                    Vec2::new(cx, cy + r * 0.88),
                    Color::from_rgba(222, 168, 96, 255),
                );
                draw_circle(cx - r * 0.22, cy - r * 0.18, r * 0.36, Color::from_rgba(255, 148, 192, 255));
                draw_circle(cx + r * 0.22, cy - r * 0.18, r * 0.36, Color::from_rgba(138, 222, 168, 255));
                draw_circle(cx, cy - r * 0.48, r * 0.34, Color::from_rgba(255, 240, 178, 255));
                draw_circle(cx, cy - r * 0.82, r * 0.14, RED);
            }
            _ => {
                // Rainbow & Cloud
                draw_circle(cx, cy - r * 0.05, r * 0.72, Color::from_rgba(238, 76, 76, 255));
                draw_circle(cx, cy - r * 0.05, r * 0.54, Color::from_rgba(248, 198, 52, 255));
                draw_circle(cx, cy - r * 0.05, r * 0.36, Color::from_rgba(88, 186, 238, 255));
                draw_rectangle(cx - r * 0.82, cy + r * 0.05, r * 1.64, r * 0.72, Color::from_rgba(255, 252, 245, 255));
                draw_circle(cx - r * 0.36, cy + r * 0.16, r * 0.34, Color::from_rgba(232, 242, 255, 255));
                draw_circle(cx + r * 0.36, cy + r * 0.16, r * 0.34, Color::from_rgba(232, 242, 255, 255));
                draw_circle(cx, cy + r * 0.06, r * 0.38, WHITE);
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
