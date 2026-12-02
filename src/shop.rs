use ::rand::Rng;
use macroquad::prelude::*;

use crate::{
    draw_button, draw_centered_text, draw_rounded_panel, draw_rounded_rect,
    draw_rounded_rect_lines, draw_top_bar, draw_wallpaper_bg, draw_wood_surface, point_in_rect,
    Difficulty,
};

const MAX_ATTEMPTS: usize = 8;
const MAX_FEATURES: usize = 5;
const FEATURE_NAMES: [&str; MAX_FEATURES] = ["Hat", "Eyes", "Nose", "Mouth", "Glasses"];

/// Distinct colors available for Purble features (4 on Beginner, 5 on Intermediate, 6 on Advanced).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureColor {
    Red,
    Blue,
    Green,
    Yellow,
    Purple,
    Orange,
}

impl FeatureColor {
    pub const ALL: [FeatureColor; 6] = [
        FeatureColor::Red,
        FeatureColor::Blue,
        FeatureColor::Green,
        FeatureColor::Yellow,
        FeatureColor::Purple,
        FeatureColor::Orange,
    ];

    pub fn to_color(self) -> Color {
        match self {
            FeatureColor::Red => Color::from_rgba(232, 72, 74, 255),
            FeatureColor::Blue => Color::from_rgba(62, 138, 236, 255),
            FeatureColor::Green => Color::from_rgba(64, 186, 98, 255),
            FeatureColor::Yellow => Color::from_rgba(246, 202, 54, 255),
            FeatureColor::Purple => Color::from_rgba(164, 86, 224, 255),
            FeatureColor::Orange => Color::from_rgba(244, 138, 52, 255),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FeatureColor::Red => "Red",
            FeatureColor::Blue => "Blue",
            FeatureColor::Green => "Green",
            FeatureColor::Yellow => "Yellow",
            FeatureColor::Purple => "Purple",
            FeatureColor::Orange => "Orange",
        }
    }

    pub fn next_in(self, count: usize) -> Self {
        let idx = Self::ALL[..count].iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(idx + 1) % count]
    }

    pub fn prev_in(self, count: usize) -> Self {
        let idx = Self::ALL[..count].iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(idx + count - 1) % count]
    }
}

/// Active and end-of-round state transitions for Purble Shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopStatus {
    Playing,
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Curious,
    Happy,
    Sad,
}

/// Stores one submitted guess together with its Mastermind feedback counts.
#[derive(Debug, Clone, Copy)]
pub struct GuessRecord {
    pub colors: [FeatureColor; MAX_FEATURES],
    pub exact: usize,
    pub misplaced: usize,
}

/// Owns all state for a single round of Purble Shop.
pub struct PurbleShopGame {
    difficulty: Difficulty,
    feature_count: usize,
    color_count: usize,
    target: [FeatureColor; MAX_FEATURES],
    current_guess: [FeatureColor; MAX_FEATURES],
    selected_slot: usize,
    history: Vec<GuessRecord>,
    status: ShopStatus,
    /// Curtain open animation progress in `[0.0, 1.0]` (`0.0` = closed, `1.0` = revealed).
    curtain_open: f32,
}

impl PurbleShopGame {
    /// Creates a new round scaled to the selected `Difficulty`.
    pub fn new(difficulty: Difficulty) -> Self {
        let (feature_count, color_count) = match difficulty {
            Difficulty::Beginner => (4, 4),
            Difficulty::Intermediate => (4, 5),
            Difficulty::Advanced => (5, 6),
        };

        let mut rng = crate::make_rng();
        let mut target = [FeatureColor::Red; MAX_FEATURES];
        for slot in target.iter_mut().take(feature_count) {
            *slot = FeatureColor::ALL[rng.gen_range(0..color_count)];
        }

        Self {
            difficulty,
            feature_count,
            color_count,
            target,
            current_guess: [FeatureColor::Red; MAX_FEATURES],
            selected_slot: 0,
            history: Vec::with_capacity(MAX_ATTEMPTS),
            status: ShopStatus::Playing,
            curtain_open: 0.0,
        }
    }

    /// Computes `(exact_matches, misplaced_matches)` without double-counting duplicate colors.
    fn evaluate_guess(
        target: &[FeatureColor; MAX_FEATURES],
        guess: &[FeatureColor; MAX_FEATURES],
        feature_count: usize,
    ) -> (usize, usize) {
        let mut exact = 0;
        let mut target_used = [false; MAX_FEATURES];
        let mut guess_used = [false; MAX_FEATURES];

        for i in 0..feature_count {
            if guess[i] == target[i] {
                exact += 1;
                target_used[i] = true;
                guess_used[i] = true;
            }
        }

        let mut misplaced = 0;
        for i in 0..feature_count {
            if guess_used[i] {
                continue;
            }
            for j in 0..feature_count {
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

        let (exact, misplaced) =
            Self::evaluate_guess(&self.target, &self.current_guess, self.feature_count);
        self.history.push(GuessRecord {
            colors: self.current_guess,
            exact,
            misplaced,
        });

        if exact == self.feature_count {
            self.status = ShopStatus::Won;
        } else if self.history.len() >= MAX_ATTEMPTS {
            self.status = ShopStatus::Lost;
        }
    }

    /// Updates and renders Purble Shop for one frame. Returns `true` to go back to the menu.
    pub fn update_and_draw(&mut self) -> bool {
        let dt = get_frame_time().min(0.05);
        let curtain_target = if self.status == ShopStatus::Playing {
            0.0
        } else {
            1.0
        };
        if self.curtain_open < curtain_target {
            self.curtain_open = (self.curtain_open + dt * 2.4).min(1.0);
        } else if self.curtain_open > curtain_target {
            self.curtain_open = (self.curtain_open - dt * 2.4).max(0.0);
        }

        let sw = screen_width();
        let sh = screen_height();

        // Cozy striped boutique wallpaper + wooden wainscot floor.
        draw_wallpaper_bg(
            0.0,
            64.0,
            sw,
            sh - 64.0,
            Color::from_rgba(244, 232, 255, 255),
            Color::from_rgba(234, 218, 248, 255),
            34.0,
        );
        draw_wood_surface(
            0.0,
            sh - 86.0,
            sw,
            86.0,
            Color::from_rgba(162, 108, 66, 255),
            Color::from_rgba(132, 82, 46, 255),
        );
        draw_line(0.0, sh - 86.0, sw, sh - 86.0, 4.0, Color::from_rgba(98, 58, 30, 255));

        if draw_top_bar(
            "Purble Shop",
            "Guess the secret Purble behind the curtain! Click slots or pick from the color tray.",
            self.difficulty,
        ) {
            return true;
        }

        let content_top = 76.0;
        let gap = 20.0;
        let left_w = ((sw - 48.0 - gap) * 0.48).clamp(370.0, 480.0);
        let right_w = ((sw - 48.0 - gap) * 0.52).clamp(400.0, 540.0);
        let total_w = left_w + gap + right_w;
        let left_x = (sw - total_w) * 0.5;
        let right_x = left_x + left_w + gap;
        let panel_h = (sh - content_top - 16.0).clamp(560.0, 636.0);

        self.draw_left_panel(left_x, content_top, left_w, panel_h);
        self.draw_history_shelf(right_x, content_top, right_w, panel_h);

        false
    }

    fn draw_left_panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        draw_rounded_panel(
            x,
            y,
            w,
            h,
            18.0,
            Color::from_rgba(255, 250, 244, 255),
            Color::from_rgba(128, 92, 178, 255),
            3.0,
        );

        // --- Mystery Shop Booth with Curtains & Wooden Counter ---
        let booth_x = x + 14.0;
        let booth_y = y + 12.0;
        let booth_w = w - 28.0;
        let booth_h = 166.0;
        let counter_h = 26.0;

        draw_rounded_rect(
            booth_x,
            booth_y,
            booth_w,
            booth_h,
            14.0,
            Color::from_rgba(58, 40, 96, 255),
        );

        // Target Purble stands behind the wooden shop counter.
        let target_mood = match self.status {
            ShopStatus::Playing => Mood::Curious,
            ShopStatus::Won => Mood::Happy,
            ShopStatus::Lost => Mood::Sad,
        };
        let show_glasses = self.feature_count == 5;
        draw_purble_character(
            x + w * 0.5,
            booth_y + 84.0,
            0.78,
            &self.target,
            show_glasses,
            target_mood,
            false,
        );

        // Animated plush curtains sliding open on Win/Loss reveal.
        draw_shop_curtains(booth_x, booth_y, booth_w, booth_h - counter_h, self.curtain_open);

        // Wooden shop counter across the front of the booth.
        draw_wood_surface(
            booth_x + 2.0,
            booth_y + booth_h - counter_h,
            booth_w - 4.0,
            counter_h,
            Color::from_rgba(176, 118, 72, 255),
            Color::from_rgba(138, 86, 46, 255),
        );
        draw_rectangle(
            booth_x,
            booth_y + booth_h - counter_h - 4.0,
            booth_w,
            6.0,
            Color::from_rgba(210, 152, 98, 255),
        );
        draw_rounded_rect_lines(
            booth_x,
            booth_y,
            booth_w,
            booth_h,
            14.0,
            2.5,
            Color::from_rgba(246, 200, 95, 255),
        );

        let target_title = match self.status {
            ShopStatus::Playing => "Secret Customer Behind Curtain",
            ShopStatus::Won => "You Cracked It! Customer Revealed!",
            ShopStatus::Lost => "Out of Guesses! Customer Was:",
        };
        draw_centered_text(
            target_title,
            x + w * 0.5,
            booth_y + booth_h - 7.0,
            15.0,
            Color::from_rgba(255, 246, 224, 255),
        );

        // --- Current Guess Builder Stage ---
        let stage_y = booth_y + booth_h + 10.0;
        let stage_h = 136.0;
        draw_rounded_rect(
            booth_x,
            stage_y,
            booth_w,
            stage_h,
            14.0,
            Color::from_rgba(242, 232, 252, 255),
        );
        draw_rounded_rect_lines(
            booth_x,
            stage_y,
            booth_w,
            stage_h,
            14.0,
            1.8,
            Color::from_rgba(182, 158, 214, 255),
        );

        draw_centered_text(
            "Your Guess Preview",
            x + w * 0.5,
            stage_y + 20.0,
            17.0,
            Color::from_rgba(68, 46, 108, 255),
        );

        draw_purble_character(
            x + w * 0.5,
            stage_y + 72.0,
            0.78,
            &self.current_guess,
            show_glasses,
            Mood::Happy,
            false,
        );
        // Mini counter ledge under the preview character.
        draw_wood_surface(
            booth_x + 2.0,
            stage_y + stage_h - 18.0,
            booth_w - 4.0,
            18.0,
            Color::from_rgba(176, 118, 72, 255),
            Color::from_rgba(138, 86, 46, 255),
        );

        // --- Feature Slot Cards ---
        let slot_gap = 8.0;
        let slot_w = (booth_w - slot_gap * (self.feature_count as f32 - 1.0)) / self.feature_count as f32;
        let slot_h = 78.0;
        let slot_y = stage_y + stage_h + 10.0;
        let (mx, my) = mouse_position();

        let key_slots = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
        ];

        for i in 0..self.feature_count {
            let sx = booth_x + i as f32 * (slot_w + slot_gap);
            let hovered = point_in_rect(mx, my, sx, slot_y, slot_w, slot_h);
            let is_selected = self.selected_slot == i;
            let fcolor = self.current_guess[i];

            if self.status == ShopStatus::Playing {
                if (hovered && is_mouse_button_pressed(MouseButton::Left))
                    || is_key_pressed(key_slots[i])
                {
                    if is_selected {
                        self.current_guess[i] = fcolor.next_in(self.color_count);
                    } else {
                        self.selected_slot = i;
                    }
                } else if hovered && is_mouse_button_pressed(MouseButton::Right) {
                    self.selected_slot = i;
                    self.current_guess[i] = fcolor.prev_in(self.color_count);
                }
            }

            let bg = if is_selected && self.status == ShopStatus::Playing {
                Color::from_rgba(235, 220, 255, 255)
            } else if hovered {
                Color::from_rgba(248, 242, 255, 255)
            } else {
                Color::from_rgba(255, 255, 255, 255)
            };
            let border = if is_selected && self.status == ShopStatus::Playing {
                Color::from_rgba(136, 72, 212, 255)
            } else {
                Color::from_rgba(165, 148, 194, 255)
            };
            draw_rounded_panel(
                sx,
                slot_y,
                slot_w,
                slot_h,
                10.0,
                bg,
                border,
                if is_selected { 2.8 } else { 1.8 },
            );

            draw_centered_text(
                FEATURE_NAMES[i],
                sx + slot_w * 0.5,
                slot_y + 18.0,
                14.0,
                Color::from_rgba(60, 48, 84, 255),
            );

            draw_circle(sx + slot_w * 0.5, slot_y + 41.0, 14.0, fcolor.to_color());
            draw_circle(
                sx + slot_w * 0.5 - 4.0,
                slot_y + 37.0,
                4.0,
                Color::new(1.0, 1.0, 1.0, 0.4),
            );
            draw_circle_lines(
                sx + slot_w * 0.5,
                slot_y + 41.0,
                14.0,
                1.8,
                Color::from_rgba(45, 35, 62, 255),
            );

            draw_centered_text(
                fcolor.label(),
                sx + slot_w * 0.5,
                slot_y + 70.0,
                13.0,
                Color::from_rgba(55, 48, 72, 255),
            );
        }

        // --- Visual Color-Palette Tray ---
        let tray_y = slot_y + slot_h + 10.0;
        let tray_h = 54.0;
        draw_rounded_rect(
            booth_x,
            tray_y,
            booth_w,
            tray_h,
            12.0,
            Color::from_rgba(232, 212, 186, 255),
        );
        draw_rounded_rect_lines(
            booth_x,
            tray_y,
            booth_w,
            tray_h,
            12.0,
            2.0,
            Color::from_rgba(162, 120, 82, 255),
        );
        draw_text(
            &format!("Paint {}:", FEATURE_NAMES[self.selected_slot]),
            booth_x + 10.0,
            tray_y + 33.0,
            15.0,
            Color::from_rgba(78, 52, 34, 255),
        );

        let swatch_area_x = booth_x + 114.0;
        let swatch_step = ((booth_w - 122.0) / self.color_count as f32).min(46.0);
        for c_idx in 0..self.color_count {
            let col = FeatureColor::ALL[c_idx];
            let cx = swatch_area_x + (c_idx as f32 + 0.5) * swatch_step;
            let cy = tray_y + tray_h * 0.5;
            let dist = ((mx - cx).powi(2) + (my - cy).powi(2)).sqrt();
            let hov = dist <= 18.0;
            let active = self.current_guess[self.selected_slot] == col;

            if hov && self.status == ShopStatus::Playing && is_mouse_button_pressed(MouseButton::Left)
            {
                self.current_guess[self.selected_slot] = col;
                self.selected_slot = (self.selected_slot + 1) % self.feature_count;
            }

            let r = if hov { 17.5 } else { 15.5 };
            draw_circle(cx + 1.0, cy + 2.0, r, Color::new(0.0, 0.0, 0.0, 0.2));
            draw_circle(cx, cy, r, col.to_color());
            draw_circle(cx - 4.0, cy - 4.0, 4.5, Color::new(1.0, 1.0, 1.0, 0.45));
            draw_circle_lines(
                cx,
                cy,
                r,
                if active { 3.0 } else { 1.8 },
                if active { WHITE } else { Color::from_rgba(52, 42, 65, 255) },
            );
        }

        // --- Submit / End-of-Round Controls ---
        let btn_y = tray_y + tray_h + 14.0;
        if self.status == ShopStatus::Playing {
            let submit_clicked = draw_button(
                x + 28.0,
                btn_y,
                w - 56.0,
                44.0,
                "Submit Guess (Enter)",
                Color::from_rgba(68, 174, 108, 255),
                WHITE,
                20.0,
            );
            if submit_clicked || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                self.submit_guess();
            }

            draw_centered_text(
                &format!(
                    "Attempt {} of {}  |  Click slot to select, click again or tray to paint",
                    self.history.len() + 1,
                    MAX_ATTEMPTS
                ),
                x + w * 0.5,
                btn_y + 66.0,
                13.5,
                Color::from_rgba(92, 80, 118, 255),
            );
        } else {
            let banner_color = if self.status == ShopStatus::Won {
                Color::from_rgba(44, 152, 86, 255)
            } else {
                Color::from_rgba(198, 64, 64, 255)
            };
            let msg = if self.status == ShopStatus::Won {
                format!("Solved in {} / {} guesses!", self.history.len(), MAX_ATTEMPTS)
            } else {
                "Out of guesses! Check the curtain reveal above.".to_owned()
            };
            draw_centered_text(&msg, x + w * 0.5, btn_y + 14.0, 18.0, banner_color);

            if draw_button(
                x + 56.0,
                btn_y + 26.0,
                w - 112.0,
                42.0,
                "Play Again",
                Color::from_rgba(118, 76, 188, 255),
                WHITE,
                20.0,
            ) {
                *self = PurbleShopGame::new(self.difficulty);
            }
        }
    }

    fn draw_history_shelf(&mut self, x: f32, y: f32, w: f32, h: f32) {
        draw_rounded_panel(
            x,
            y,
            w,
            h,
            18.0,
            Color::from_rgba(255, 251, 245, 255),
            Color::from_rgba(128, 92, 178, 255),
            3.0,
        );

        draw_text(
            "History Shelf",
            x + 18.0,
            y + 34.0,
            24.0,
            Color::from_rgba(68, 46, 108, 255),
        );

        if draw_button(
            x + w - 132.0,
            y + 10.0,
            116.0,
            34.0,
            "New Round",
            Color::from_rgba(128, 92, 192, 255),
            WHITE,
            16.0,
        ) {
            *self = PurbleShopGame::new(self.difficulty);
            return;
        }

        let header_y = y + 60.0;
        draw_text("Portrait", x + 56.0, header_y, 15.0, Color::from_rgba(92, 78, 118, 255));
        draw_text("Features", x + 132.0, header_y, 15.0, Color::from_rgba(92, 78, 118, 255));
        draw_text("Feedback Pins", x + w - 152.0, header_y, 15.0, Color::from_rgba(92, 78, 118, 255));

        let rows_y = y + 68.0;
        let row_h = ((h - 122.0) / MAX_ATTEMPTS as f32).clamp(48.0, 60.0);
        let show_glasses = self.feature_count == 5;

        for row_idx in 0..MAX_ATTEMPTS {
            let ry = rows_y + row_idx as f32 * row_h;
            let row_bg = if row_idx % 2 == 0 {
                Color::from_rgba(246, 240, 252, 255)
            } else {
                Color::from_rgba(252, 248, 255, 255)
            };
            draw_rounded_rect(x + 12.0, ry, w - 24.0, row_h - 6.0, 10.0, row_bg);
            draw_rounded_rect_lines(
                x + 12.0,
                ry,
                w - 24.0,
                row_h - 6.0,
                10.0,
                1.4,
                Color::from_rgba(214, 202, 232, 255),
            );
            // Wooden shelf ledge at the bottom of each row.
            draw_rectangle(
                x + 14.0,
                ry + row_h - 10.0,
                w - 28.0,
                4.0,
                Color::from_rgba(182, 134, 92, 210),
            );

            let cy = ry + (row_h - 8.0) * 0.5;
            draw_text(
                &format!("#{}", row_idx + 1),
                x + 20.0,
                cy + 5.0,
                17.0,
                Color::from_rgba(104, 88, 134, 255),
            );

            if let Some(record) = self.history.get(row_idx) {
                // Miniature portrait of the guessed Purble!
                draw_purble_character(
                    x + 78.0,
                    cy + 2.0,
                    0.29,
                    &record.colors,
                    show_glasses,
                    Mood::Happy,
                    false,
                );

                // Compact color dots next to the portrait.
                let dots_x = x + 126.0;
                let dot_step = 24.0;
                for i in 0..self.feature_count {
                    let cx = dots_x + i as f32 * dot_step;
                    draw_circle(cx, cy, 9.0, record.colors[i].to_color());
                    draw_circle_lines(cx, cy, 9.0, 1.4, Color::from_rgba(52, 42, 68, 255));
                }

                // Clear Mastermind feedback pins on the right.
                let pin_start_x = x + w - (self.feature_count as f32 * 25.0) - 24.0;
                for p in 0..self.feature_count {
                    let px = pin_start_x + p as f32 * 25.0;
                    if p < record.exact {
                        draw_circle(px, cy, 9.5, Color::from_rgba(52, 178, 88, 255));
                        draw_circle_lines(px, cy, 9.5, 1.5, Color::from_rgba(26, 108, 48, 255));
                        draw_line(px - 4.0, cy, px - 1.0, cy + 3.5, 2.2, WHITE);
                        draw_line(px - 1.0, cy + 3.5, px + 4.5, cy - 3.5, 2.2, WHITE);
                    } else if p < record.exact + record.misplaced {
                        draw_circle(px, cy, 9.0, Color::from_rgba(244, 198, 42, 255));
                        draw_circle_lines(px, cy, 9.0, 1.5, Color::from_rgba(148, 108, 12, 255));
                    } else {
                        draw_circle(px, cy, 7.0, Color::from_rgba(216, 210, 226, 255));
                        draw_circle_lines(px, cy, 7.0, 1.2, Color::from_rgba(176, 168, 192, 255));
                    }
                }
            } else {
                draw_text(
                    "Empty shelf slot",
                    x + 122.0,
                    cy + 5.0,
                    14.0,
                    Color::from_rgba(182, 172, 198, 255),
                );
            }
        }

        // Clean 3-pin legend neatly inside bottom margins.
        let leg_y = y + h - 26.0;
        draw_circle(x + 26.0, leg_y, 7.5, Color::from_rgba(52, 178, 88, 255));
        draw_line(x + 23.0, leg_y, x + 25.5, leg_y + 2.8, 1.8, WHITE);
        draw_line(x + 25.5, leg_y + 2.8, x + 30.0, leg_y - 3.0, 1.8, WHITE);
        draw_text("= Exact", x + 39.0, leg_y + 5.0, 14.0, Color::from_rgba(62, 54, 78, 255));

        let mid1 = x + w * 0.34;
        draw_circle(mid1, leg_y, 7.5, Color::from_rgba(244, 198, 42, 255));
        draw_circle_lines(mid1, leg_y, 7.5, 1.2, Color::from_rgba(148, 108, 12, 255));
        draw_text(
            "= Wrong Slot",
            mid1 + 12.0,
            leg_y + 5.0,
            14.0,
            Color::from_rgba(62, 54, 78, 255),
        );

        let mid2 = x + w * 0.70;
        draw_circle(mid2, leg_y, 6.5, Color::from_rgba(216, 210, 226, 255));
        draw_circle_lines(mid2, leg_y, 6.5, 1.2, Color::from_rgba(176, 168, 192, 255));
        draw_text(
            "= Miss",
            mid2 + 11.0,
            leg_y + 5.0,
            14.0,
            Color::from_rgba(62, 54, 78, 255),
        );
    }
}

/// Draws pleated shop curtains that part smoothly as `open` goes from `0.0` to `1.0`.
fn draw_shop_curtains(x: f32, y: f32, w: f32, h: f32, open: f32) {
    let closed_frac = 1.0 - open.clamp(0.0, 1.0);
    let half_w = w * 0.5;
    let panel_w = (half_w * (0.16 + 0.84 * closed_frac)).max(16.0);

    let curtain_base = Color::from_rgba(148, 38, 76, 255);
    let curtain_fold = Color::from_rgba(112, 24, 56, 255);
    let curtain_lit = Color::from_rgba(182, 56, 98, 255);

    // Left curtain + pleats.
    draw_rectangle(x, y, panel_w, h, curtain_base);
    let pleats = 4;
    let pw = panel_w / pleats as f32;
    for i in 0..pleats {
        let px = x + i as f32 * pw;
        draw_rectangle(px, y, pw * 0.35, h, curtain_fold);
        draw_rectangle(px + pw * 0.45, y, pw * 0.25, h, curtain_lit);
    }
    draw_line(x + panel_w, y, x + panel_w, y + h, 2.5, Color::from_rgba(246, 200, 95, 255));

    // Right curtain + pleats.
    let rx = x + w - panel_w;
    draw_rectangle(rx, y, panel_w, h, curtain_base);
    for i in 0..pleats {
        let px = rx + i as f32 * pw;
        draw_rectangle(px, y, pw * 0.35, h, curtain_fold);
        draw_rectangle(px + pw * 0.45, y, pw * 0.25, h, curtain_lit);
    }
    draw_line(rx, y, rx, y + h, 2.5, Color::from_rgba(246, 200, 95, 255));

    // Top valence rod with scalloped gold trim.
    draw_rectangle(x, y, w, 14.0, Color::from_rgba(122, 28, 62, 255));
    draw_line(x, y + 14.0, x + w, y + 14.0, 3.0, Color::from_rgba(246, 200, 95, 255));

    // Mystery badge when curtains are closed.
    if closed_frac > 0.72 {
        let cx = x + w * 0.5;
        let cy = y + h * 0.54;
        draw_circle(cx, cy, 26.0, Color::from_rgba(68, 42, 108, 255));
        draw_circle_lines(cx, cy, 26.0, 2.5, Color::from_rgba(246, 200, 95, 255));
        draw_centered_text("?", cx, cy + 12.0, 36.0, Color::from_rgba(255, 230, 120, 255));
    }
}

/// Renders an expressive, layered Purble character with animated blinking,
/// eyebrows, detailed hat with outlined pom-pom, glossy nose, smile, and optional glasses.
fn draw_purble_character(
    cx: f32,
    cy: f32,
    scale: f32,
    features: &[FeatureColor; MAX_FEATURES],
    show_glasses: bool,
    mood: Mood,
    hidden: bool,
) {
    if hidden {
        draw_circle(cx, cy + 8.0 * scale, 40.0 * scale, Color::from_rgba(38, 24, 66, 255));
        draw_centered_text("?", cx, cy + 20.0 * scale, 44.0 * scale, GOLD);
        return;
    }

    let hat_col = features[0].to_color();
    let eye_col = features[1].to_color();
    let nose_col = features[2].to_color();
    let mouth_col = features[3].to_color();
    let glasses_col = features[4].to_color();
    let outline = Color::from_rgba(48, 32, 72, 255);

    // Fuzzy shoulders / body behind the counter.
    draw_ellipse(
        cx,
        cy + 46.0 * scale,
        44.0 * scale,
        24.0 * scale,
        0.0,
        Color::from_rgba(176, 130, 224, 255),
    );
    draw_ellipse_lines(cx, cy + 46.0 * scale, 44.0 * scale, 24.0 * scale, 0.0, 2.0 * scale.max(0.6), outline);

    // Round Purble head with shading & rosy cheeks.
    draw_circle(cx, cy + 8.0 * scale, 40.0 * scale, Color::from_rgba(202, 162, 242, 255));
    draw_circle(cx - 8.0 * scale, cy - 2.0 * scale, 30.0 * scale, Color::from_rgba(218, 184, 248, 255));
    draw_circle_lines(cx, cy + 8.0 * scale, 40.0 * scale, 2.2 * scale.max(0.7), outline);
    draw_ellipse(cx - 23.0 * scale, cy + 16.0 * scale, 7.5 * scale, 4.5 * scale, 0.0, Color::new(1.0, 0.55, 0.65, 0.45));
    draw_ellipse(cx + 23.0 * scale, cy + 16.0 * scale, 7.5 * scale, 4.5 * scale, 0.0, Color::new(1.0, 0.55, 0.65, 0.45));

    // Feature 0: Detailed Hat (cone + decorative stripe + curved brim + outlined pom-pom).
    draw_triangle(
        Vec2::new(cx - 32.0 * scale, cy - 22.0 * scale),
        Vec2::new(cx + 32.0 * scale, cy - 22.0 * scale),
        Vec2::new(cx, cy - 70.0 * scale),
        hat_col,
    );
    draw_triangle_lines(
        Vec2::new(cx - 32.0 * scale, cy - 22.0 * scale),
        Vec2::new(cx + 32.0 * scale, cy - 22.0 * scale),
        Vec2::new(cx, cy - 70.0 * scale),
        1.8 * scale.max(0.6),
        outline,
    );
    // Hat band & rounded brim.
    draw_rounded_rect(
        cx - 38.0 * scale,
        cy - 26.0 * scale,
        76.0 * scale,
        10.0 * scale,
        5.0 * scale,
        hat_col,
    );
    draw_rounded_rect_lines(
        cx - 38.0 * scale,
        cy - 26.0 * scale,
        76.0 * scale,
        10.0 * scale,
        5.0 * scale,
        1.6 * scale.max(0.6),
        outline,
    );
    // Outlined pom-pom so it always stands out cleanly on light panels.
    draw_circle(cx, cy - 70.0 * scale, 7.0 * scale, Color::from_rgba(255, 250, 236, 255));
    draw_circle_lines(cx, cy - 70.0 * scale, 7.0 * scale, 1.8 * scale.max(0.6), outline);

    // Feature 1: Expressive animated blinking eyes + eyebrows.
    let blink_cycle = (get_time() % 3.8) as f32;
    let is_blinking = blink_cycle > 3.64 && scale > 0.45;
    for dir in [-1.0_f32, 1.0_f32] {
        let ex = cx + dir * 15.0 * scale;
        let ey = cy + 0.0 * scale;

        // Expressive eyebrows.
        let (by_in, by_out) = match mood {
            Mood::Curious => (ey - 15.0 * scale, ey - 13.0 * scale),
            Mood::Happy => (ey - 17.0 * scale, ey - 14.0 * scale),
            Mood::Sad => (ey - 12.0 * scale, ey - 16.0 * scale),
        };
        draw_line(
            ex - dir * 7.0 * scale,
            by_in,
            ex + dir * 8.0 * scale,
            by_out,
            2.6 * scale.max(0.7),
            outline,
        );

        if is_blinking {
            draw_line(
                ex - 9.0 * scale,
                ey,
                ex + 9.0 * scale,
                ey,
                2.8 * scale,
                outline,
            );
        } else {
            draw_circle(ex, ey, 10.5 * scale, WHITE);
            draw_circle(ex, ey, 7.2 * scale, eye_col);
            draw_circle(ex, ey, 3.4 * scale, Color::from_rgba(24, 18, 36, 255));
            draw_circle(ex - 2.4 * scale, ey - 2.4 * scale, 2.0 * scale, WHITE);
            draw_circle_lines(ex, ey, 10.5 * scale, 1.6 * scale.max(0.6), outline);
        }
    }

    // Optional Feature 4 (Advanced mode): Stylish colored glasses frames.
    if show_glasses {
        let g_thick = 2.8 * scale.max(0.7);
        for dir in [-1.0_f32, 1.0_f32] {
            let ex = cx + dir * 15.0 * scale;
            let ey = cy + 0.0 * scale;
            draw_circle_lines(ex, ey, 12.5 * scale, g_thick, glasses_col);
        }
        draw_line(cx - 3.0 * scale, cy, cx + 3.0 * scale, cy, g_thick, glasses_col);
    }

    // Feature 2: Glossy button nose.
    draw_circle(cx, cy + 14.0 * scale, 7.8 * scale, nose_col);
    draw_circle(cx - 2.2 * scale, cy + 11.8 * scale, 2.3 * scale, Color::new(1.0, 1.0, 1.0, 0.55));
    draw_circle_lines(cx, cy + 14.0 * scale, 7.8 * scale, 1.6 * scale.max(0.6), outline);

    // Feature 3: Expressive mouth.
    let steps = 8;
    let mouth_w = 17.0 * scale;
    let mouth_y = cy + 28.0 * scale;
    let curve_dir = if mood == Mood::Sad { -5.0 } else { 7.5 };
    for s in 0..steps {
        let t0 = (s as f32 / steps as f32) * 2.0 - 1.0;
        let t1 = ((s + 1) as f32 / steps as f32) * 2.0 - 1.0;
        let x0 = cx + t0 * mouth_w;
        let y0 = mouth_y + (1.0 - t0 * t0) * curve_dir * scale;
        let x1 = cx + t1 * mouth_w;
        let y1 = mouth_y + (1.0 - t1 * t1) * curve_dir * scale;
        draw_line(x0, y0, x1, y1, 4.5 * scale.max(0.9), mouth_col);
    }
}
