use macroquad::prelude::*;
use rand::Rng;

use crate::{draw_button, draw_centered_text, draw_top_bar, point_in_rect};

const MAX_ATTEMPTS: usize = 8;
const FEATURE_NAMES: [&str; 4] = ["Hat", "Eyes", "Nose", "Mouth"];

/// The 5 distinct colors available for each Purble feature.
/// Deriving `Copy` lets us pass colors by value without transferring ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureColor {
    Red,
    Blue,
    Green,
    Yellow,
    Purple,
}

impl FeatureColor {
    pub const ALL: [FeatureColor; 5] = [
        FeatureColor::Red,
        FeatureColor::Blue,
        FeatureColor::Green,
        FeatureColor::Yellow,
        FeatureColor::Purple,
    ];

    pub fn to_color(self) -> Color {
        match self {
            FeatureColor::Red => Color::from_rgba(230, 72, 72, 255),
            FeatureColor::Blue => Color::from_rgba(64, 140, 235, 255),
            FeatureColor::Green => Color::from_rgba(66, 185, 96, 255),
            FeatureColor::Yellow => Color::from_rgba(245, 200, 52, 255),
            FeatureColor::Purple => Color::from_rgba(162, 86, 224, 255),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FeatureColor::Red => "Red",
            FeatureColor::Blue => "Blue",
            FeatureColor::Green => "Green",
            FeatureColor::Yellow => "Yellow",
            FeatureColor::Purple => "Purple",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

/// Game-over and active state transitions for Purble Shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopStatus {
    Playing,
    Won,
    Lost,
}

/// Stores one submitted guess together with its Mastermind feedback counts.
#[derive(Debug, Clone, Copy)]
pub struct GuessRecord {
    pub colors: [FeatureColor; 4],
    pub exact: usize,
    pub misplaced: usize,
}

/// Owns all state for a single round of Purble Shop.
pub struct PurbleShopGame {
    target: [FeatureColor; 4],
    current_guess: [FeatureColor; 4],
    history: Vec<GuessRecord>,
    status: ShopStatus,
}

impl PurbleShopGame {
    /// Creates a new round with a randomly generated 4-feature target character.
    pub fn new() -> Self {
        let mut rng = crate::make_rng();
        let target = [
            FeatureColor::ALL[rng.gen_range(0..FeatureColor::ALL.len())],
            FeatureColor::ALL[rng.gen_range(0..FeatureColor::ALL.len())],
            FeatureColor::ALL[rng.gen_range(0..FeatureColor::ALL.len())],
            FeatureColor::ALL[rng.gen_range(0..FeatureColor::ALL.len())],
        ];

        Self {
            target,
            current_guess: [FeatureColor::Red; 4],
            history: Vec::with_capacity(MAX_ATTEMPTS),
            status: ShopStatus::Playing,
        }
    }

    /// Computes `(exact_matches, misplaced_matches)` without double-counting duplicate colors.
    fn evaluate_guess(target: &[FeatureColor; 4], guess: &[FeatureColor; 4]) -> (usize, usize) {
        let mut exact = 0;
        let mut target_used = [false; 4];
        let mut guess_used = [false; 4];

        // First pass: find right color in the right slot.
        for i in 0..4 {
            if guess[i] == target[i] {
                exact += 1;
                target_used[i] = true;
                guess_used[i] = true;
            }
        }

        // Second pass: find right color in a different remaining slot.
        let mut misplaced = 0;
        for i in 0..4 {
            if guess_used[i] {
                continue;
            }
            for j in 0..4 {
                if !target_used[j] && guess[i] == target[j] {
                    misplaced += 1;
                    target_used[j] = true;
                    break;
                }
            }
        }

        (exact, misplaced)
    }

    fn submit_guess(&mut self) {
        if self.status != ShopStatus::Playing {
            return;
        }

        let (exact, misplaced) = Self::evaluate_guess(&self.target, &self.current_guess);
        self.history.push(GuessRecord {
            colors: self.current_guess,
            exact,
            misplaced,
        });

        // Transition game state when all 4 match or max attempts are reached.
        if exact == 4 {
            self.status = ShopStatus::Won;
        } else if self.history.len() >= MAX_ATTEMPTS {
            self.status = ShopStatus::Lost;
        }
    }

    /// Updates and renders Purble Shop for one frame. Returns `true` to go back to the menu.
    pub fn update_and_draw(&mut self) -> bool {
        clear_background(Color::from_rgba(244, 236, 255, 255));

        if draw_top_bar(
            "Purble Shop",
            "Deduce the hidden 4-feature Purble! Click slots to cycle colors.",
        ) {
            return true;
        }

        let sw = screen_width();
        let sh = screen_height();
        let content_top = 82.0;

        // Responsive two-column layout: left builder/target, right guess history board.
        let left_w = (sw * 0.44).clamp(360.0, 480.0);
        let right_w = (sw - left_w - 64.0).clamp(380.0, 560.0);
        let total_w = left_w + 24.0 + right_w;
        let left_x = (sw - total_w) * 0.5;
        let right_x = left_x + left_w + 24.0;
        let panel_h = (sh - content_top - 22.0).max(560.0);

        self.draw_left_panel(left_x, content_top, left_w, panel_h);
        self.draw_history_panel(right_x, content_top, right_w, panel_h);

        false
    }

    fn draw_left_panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        // Left panel backdrop.
        draw_rectangle(x, y, w, h, Color::from_rgba(255, 251, 255, 255));
        draw_rectangle_lines(x, y, w, h, 2.5, Color::from_rgba(145, 115, 195, 255));

        // --- Mystery Target Box (top) ---
        let target_h = 190.0;
        draw_rectangle(
            x + 14.0,
            y + 14.0,
            w - 28.0,
            target_h,
            Color::from_rgba(68, 46, 108, 255),
        );
        draw_rectangle_lines(
            x + 14.0,
            y + 14.0,
            w - 28.0,
            target_h,
            2.5,
            Color::from_rgba(246, 200, 95, 255),
        );

        let reveal_target = self.status != ShopStatus::Playing;
        draw_purble_character(
            x + w * 0.5,
            y + 122.0,
            0.85,
            &self.target,
            !reveal_target,
        );

        let target_title = match self.status {
            ShopStatus::Playing => "Secret Target (Hidden)",
            ShopStatus::Won => "You Cracked It! Target Revealed:",
            ShopStatus::Lost => "Out of Guesses! Target Was:",
        };
        draw_centered_text(
            target_title,
            x + w * 0.5,
            y + 38.0,
            19.0,
            Color::from_rgba(255, 232, 130, 255),
        );

        // --- Current Guess Builder (middle) ---
        let builder_y = y + target_h + 28.0;
        draw_centered_text(
            "Your Current Guess",
            x + w * 0.5,
            builder_y + 18.0,
            22.0,
            Color::from_rgba(68, 46, 108, 255),
        );

        // Live preview of the player's current guess character.
        draw_purble_character(
            x + w * 0.5,
            builder_y + 108.0,
            0.88,
            &self.current_guess,
            false,
        );

        // 4 clickable feature slots (Hat, Eyes, Nose, Mouth).
        let slot_gap = 10.0;
        let slot_w = (w - 28.0 - slot_gap * 3.0) / 4.0;
        let slot_h = 92.0;
        let slot_y = builder_y + 178.0;
        let (mx, my) = mouse_position();

        let key_slots = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
        ];

        for i in 0..4 {
            let sx = x + 14.0 + i as f32 * (slot_w + slot_gap);
            let hovered = point_in_rect(mx, my, sx, slot_y, slot_w, slot_h);
            let fcolor = self.current_guess[i];

            if self.status == ShopStatus::Playing {
                if (hovered && is_mouse_button_pressed(MouseButton::Left))
                    || is_key_pressed(key_slots[i])
                {
                    self.current_guess[i] = fcolor.next();
                } else if hovered && is_mouse_button_pressed(MouseButton::Right) {
                    self.current_guess[i] = fcolor.prev();
                }
            }

            let bg = if hovered && self.status == ShopStatus::Playing {
                Color::from_rgba(242, 232, 255, 255)
            } else {
                Color::from_rgba(248, 245, 252, 255)
            };
            draw_rectangle(sx, slot_y, slot_w, slot_h, bg);
            draw_rectangle_lines(
                sx,
                slot_y,
                slot_w,
                slot_h,
                if hovered { 3.0 } else { 2.0 },
                Color::from_rgba(120, 90, 170, 255),
            );

            draw_centered_text(
                FEATURE_NAMES[i],
                sx + slot_w * 0.5,
                slot_y + 20.0,
                16.0,
                Color::from_rgba(60, 50, 80, 255),
            );

            draw_circle(sx + slot_w * 0.5, slot_y + 48.0, 16.0, fcolor.to_color());
            draw_circle_lines(sx + slot_w * 0.5, slot_y + 48.0, 16.0, 2.0, Color::from_rgba(40, 35, 50, 255));

            draw_centered_text(
                fcolor.label(),
                sx + slot_w * 0.5,
                slot_y + 82.0,
                15.0,
                Color::from_rgba(50, 45, 65, 255),
            );
        }

        // --- Action Buttons (bottom) ---
        let btn_y = slot_y + slot_h + 18.0;
        if self.status == ShopStatus::Playing {
            let submit_clicked = draw_button(
                x + 28.0,
                btn_y,
                w - 56.0,
                46.0,
                "Submit Guess (Enter)",
                Color::from_rgba(74, 175, 110, 255),
                WHITE,
                21.0,
            );
            if submit_clicked || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                self.submit_guess();
            }

            draw_centered_text(
                &format!("Attempt {} of {}", self.history.len() + 1, MAX_ATTEMPTS),
                x + w * 0.5,
                btn_y + 70.0,
                17.0,
                Color::from_rgba(95, 85, 120, 255),
            );
        } else {
            let banner_color = if self.status == ShopStatus::Won {
                Color::from_rgba(46, 155, 86, 255)
            } else {
                Color::from_rgba(195, 68, 68, 255)
            };
            let msg = if self.status == ShopStatus::Won {
                format!("Victory in {} / {} guesses!", self.history.len(), MAX_ATTEMPTS)
            } else {
                "Better luck next time!".to_owned()
            };
            draw_centered_text(&msg, x + w * 0.5, btn_y + 18.0, 22.0, banner_color);

            if draw_button(
                x + 48.0,
                btn_y + 32.0,
                w - 96.0,
                44.0,
                "Play Again",
                Color::from_rgba(115, 78, 185, 255),
                WHITE,
                21.0,
            ) {
                *self = PurbleShopGame::new();
            }
        }
    }

    fn draw_history_panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        draw_rectangle(x, y, w, h, Color::from_rgba(255, 252, 248, 255));
        draw_rectangle_lines(x, y, w, h, 2.5, Color::from_rgba(145, 115, 195, 255));

        draw_text(
            "Guess History & Clues",
            x + 18.0,
            y + 32.0,
            24.0,
            Color::from_rgba(68, 46, 108, 255),
        );

        if draw_button(
            x + w - 124.0,
            y + 10.0,
            108.0,
            32.0,
            "New Round",
            Color::from_rgba(128, 92, 192, 255),
            WHITE,
            16.0,
        ) {
            *self = PurbleShopGame::new();
            return;
        }

        // Column headers for the 4 slots + feedback.
        let col_start_x = x + 64.0;
        let col_step = ((w - 230.0) / 4.0).clamp(44.0, 68.0);
        for (i, name) in FEATURE_NAMES.iter().enumerate() {
            draw_centered_text(
                name,
                col_start_x + i as f32 * col_step,
                y + 62.0,
                16.0,
                Color::from_rgba(90, 80, 115, 255),
            );
        }
        draw_text(
            "Clue Pegs",
            col_start_x + 4.0 * col_step + 14.0,
            y + 62.0,
            16.0,
            Color::from_rgba(90, 80, 115, 255),
        );

        // Draw 8 attempt rows.
        let row_h = ((h - 145.0) / MAX_ATTEMPTS as f32).clamp(46.0, 62.0);
        let rows_y = y + 74.0;

        for row_idx in 0..MAX_ATTEMPTS {
            let ry = rows_y + row_idx as f32 * row_h;
            let row_bg = if row_idx % 2 == 0 {
                Color::from_rgba(246, 241, 252, 255)
            } else {
                Color::from_rgba(252, 249, 255, 255)
            };
            draw_rectangle(x + 12.0, ry, w - 24.0, row_h - 4.0, row_bg);
            draw_rectangle_lines(
                x + 12.0,
                ry,
                w - 24.0,
                row_h - 4.0,
                1.5,
                Color::from_rgba(218, 208, 232, 255),
            );

            let cy = ry + (row_h - 4.0) * 0.5;
            draw_text(
                &format!("#{}", row_idx + 1),
                x + 22.0,
                cy + 6.0,
                18.0,
                Color::from_rgba(110, 95, 140, 255),
            );

            if let Some(record) = self.history.get(row_idx) {
                for i in 0..4 {
                    let cx = col_start_x + i as f32 * col_step;
                    draw_circle(cx, cy, 15.0, record.colors[i].to_color());
                    draw_circle_lines(cx, cy, 15.0, 2.0, Color::from_rgba(45, 40, 60, 255));
                }

                // Draw feedback pegs: green check for exact, yellow dot for misplaced.
                let peg_start_x = col_start_x + 4.0 * col_step + 24.0;
                for p in 0..4 {
                    let px = peg_start_x + p as f32 * 28.0;
                    if p < record.exact {
                        // Green check peg (right color, right slot).
                        draw_circle(px, cy, 10.0, Color::from_rgba(52, 178, 88, 255));
                        draw_line(px - 4.0, cy, px - 1.0, cy + 4.0, 2.5, WHITE);
                        draw_line(px - 1.0, cy + 4.0, px + 5.0, cy - 4.0, 2.5, WHITE);
                    } else if p < record.exact + record.misplaced {
                        // Yellow dot peg (right color, wrong slot).
                        draw_circle(px, cy, 9.0, Color::from_rgba(242, 195, 42, 255));
                        draw_circle_lines(px, cy, 9.0, 1.5, Color::from_rgba(140, 105, 10, 255));
                    } else {
                        // Empty slot peg.
                        draw_circle(px, cy, 7.0, Color::from_rgba(220, 215, 228, 255));
                    }
                }
            } else {
                // Unfilled future attempt row.
                for i in 0..4 {
                    let cx = col_start_x + i as f32 * col_step;
                    draw_circle_lines(cx, cy, 13.0, 1.5, Color::from_rgba(205, 198, 220, 255));
                }
            }
        }

        // Legend at bottom of history panel.
        let leg_y = y + h - 42.0;
        draw_circle(x + 30.0, leg_y, 9.0, Color::from_rgba(52, 178, 88, 255));
        draw_line(x + 26.0, leg_y, x + 29.0, leg_y + 4.0, 2.0, WHITE);
        draw_line(x + 29.0, leg_y + 4.0, x + 35.0, leg_y - 4.0, 2.0, WHITE);
        draw_text(
            "= Right Color & Slot",
            x + 46.0,
            leg_y + 5.0,
            16.0,
            Color::from_rgba(60, 55, 75, 255),
        );

        let mid_x = x + w * 0.52;
        draw_circle(mid_x, leg_y, 8.5, Color::from_rgba(242, 195, 42, 255));
        draw_circle_lines(mid_x, leg_y, 8.5, 1.5, Color::from_rgba(140, 105, 10, 255));
        draw_text(
            "= Right Color, Wrong Slot",
            mid_x + 15.0,
            leg_y + 5.0,
            16.0,
            Color::from_rgba(60, 55, 75, 255),
        );
    }
}

/// Renders a procedural Purble character face using Hat, Eyes, Nose, and Mouth colors.
/// When `hidden` is `true`, draws a mystery silhouette instead of revealing the features.
fn draw_purble_character(
    cx: f32,
    cy: f32,
    scale: f32,
    features: &[FeatureColor; 4],
    hidden: bool,
) {
    if hidden {
        // Mystery silhouette.
        draw_circle(cx, cy + 8.0 * scale, 42.0 * scale, Color::from_rgba(40, 26, 68, 255));
        draw_triangle(
            Vec2::new(cx - 32.0 * scale, cy - 22.0 * scale),
            Vec2::new(cx + 32.0 * scale, cy - 22.0 * scale),
            Vec2::new(cx, cy - 72.0 * scale),
            Color::from_rgba(40, 26, 68, 255),
        );
        draw_centered_text(
            "?",
            cx,
            cy + 24.0 * scale,
            48.0 * scale,
            Color::from_rgba(255, 224, 110, 255),
        );
        return;
    }

    let hat_col = features[0].to_color();
    let eye_col = features[1].to_color();
    let nose_col = features[2].to_color();
    let mouth_col = features[3].to_color();

    // Purble head.
    draw_circle(cx, cy + 10.0 * scale, 42.0 * scale, Color::from_rgba(214, 178, 245, 255));
    draw_circle_lines(cx, cy + 10.0 * scale, 42.0 * scale, 2.5, Color::from_rgba(60, 42, 95, 255));

    // Feature 0: Hat (brim + party cone + pom-pom).
    draw_triangle(
        Vec2::new(cx - 34.0 * scale, cy - 20.0 * scale),
        Vec2::new(cx + 34.0 * scale, cy - 20.0 * scale),
        Vec2::new(cx, cy - 72.0 * scale),
        hat_col,
    );
    draw_triangle_lines(
        Vec2::new(cx - 34.0 * scale, cy - 20.0 * scale),
        Vec2::new(cx + 34.0 * scale, cy - 20.0 * scale),
        Vec2::new(cx, cy - 72.0 * scale),
        2.0,
        Color::from_rgba(45, 35, 65, 255),
    );
    draw_rectangle(
        cx - 38.0 * scale,
        cy - 24.0 * scale,
        76.0 * scale,
        9.0 * scale,
        hat_col,
    );
    draw_circle(cx, cy - 72.0 * scale, 6.0 * scale, WHITE);

    // Feature 1: Eyes (white sclera + colored irises + pupils).
    for dir in [-1.0_f32, 1.0_f32] {
        let ex = cx + dir * 16.0 * scale;
        let ey = cy + 2.0 * scale;
        draw_circle(ex, ey, 11.0 * scale, WHITE);
        draw_circle(ex, ey, 7.5 * scale, eye_col);
        draw_circle(ex, ey, 3.5 * scale, Color::from_rgba(25, 20, 35, 255));
        draw_circle_lines(ex, ey, 11.0 * scale, 1.5, Color::from_rgba(45, 35, 65, 255));
    }

    // Feature 2: Nose.
    draw_circle(cx, cy + 16.0 * scale, 8.0 * scale, nose_col);
    draw_circle_lines(cx, cy + 16.0 * scale, 8.0 * scale, 1.8, Color::from_rgba(45, 35, 65, 255));

    // Feature 3: Mouth (cheerful smile polyline in mouth_col).
    let steps = 8;
    let mouth_w = 18.0 * scale;
    let mouth_y = cy + 31.0 * scale;
    for s in 0..steps {
        let t0 = (s as f32 / steps as f32) * 2.0 - 1.0;
        let t1 = ((s + 1) as f32 / steps as f32) * 2.0 - 1.0;
        let x0 = cx + t0 * mouth_w;
        let y0 = mouth_y + (1.0 - t0 * t0) * 8.0 * scale;
        let x1 = cx + t1 * mouth_w;
        let y1 = mouth_y + (1.0 - t1 * t1) * 8.0 * scale;
        draw_line(x0, y0, x1, y1, 5.0 * scale, mouth_col);
    }
}
