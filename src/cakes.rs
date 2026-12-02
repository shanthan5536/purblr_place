use ::rand::Rng;
use macroquad::prelude::*;

use crate::{
    draw_button, draw_centered_text, draw_checkered_tiles, draw_rounded_panel,
    draw_rounded_rect, draw_rounded_rect_lines, draw_top_bar, draw_wallpaper_bg,
    draw_wood_surface, point_in_rect, Difficulty,
};

const STATION_COUNT: usize = 5;
const STATION_NAMES: [&str; STATION_COUNT] = [
    "1. Pan",
    "2. Batter",
    "3. Icing",
    "4. Topping",
    "5. Ship!",
];
const ADVANCED_ORDER_SECS: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanShape {
    Square,
    Circle,
    Heart,
}

impl PanShape {
    pub const ALL: [PanShape; 3] = [PanShape::Square, PanShape::Circle, PanShape::Heart];

    pub fn label(self) -> &'static str {
        match self {
            PanShape::Square => "Square",
            PanShape::Circle => "Circle",
            PanShape::Heart => "Heart",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatterFlavor {
    Chocolate,
    Vanilla,
    Strawberry,
}

impl BatterFlavor {
    pub const ALL: [BatterFlavor; 3] = [
        BatterFlavor::Chocolate,
        BatterFlavor::Vanilla,
        BatterFlavor::Strawberry,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BatterFlavor::Chocolate => "Chocolate",
            BatterFlavor::Vanilla => "Vanilla",
            BatterFlavor::Strawberry => "Strawberry",
        }
    }

    pub fn color(self) -> Color {
        match self {
            BatterFlavor::Chocolate => Color::from_rgba(124, 72, 46, 255),
            BatterFlavor::Vanilla => Color::from_rgba(244, 224, 166, 255),
            BatterFlavor::Strawberry => Color::from_rgba(240, 144, 168, 255),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcingColor {
    Cream,
    Pink,
    Fudge,
    Blueberry,
}

impl IcingColor {
    pub const ALL: [IcingColor; 4] = [
        IcingColor::Cream,
        IcingColor::Pink,
        IcingColor::Fudge,
        IcingColor::Blueberry,
    ];

    pub fn label(self) -> &'static str {
        match self {
            IcingColor::Cream => "Cream",
            IcingColor::Pink => "Pink",
            IcingColor::Fudge => "Fudge",
            IcingColor::Blueberry => "Blueberry",
        }
    }

    pub fn color(self) -> Color {
        match self {
            IcingColor::Cream => Color::from_rgba(255, 250, 234, 255),
            IcingColor::Pink => Color::from_rgba(255, 134, 184, 255),
            IcingColor::Fudge => Color::from_rgba(84, 46, 28, 255),
            IcingColor::Blueberry => Color::from_rgba(98, 152, 236, 255),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topping {
    Cherry,
    Sprinkles,
    Star,
}

impl Topping {
    pub const ALL: [Topping; 3] = [Topping::Cherry, Topping::Sprinkles, Topping::Star];

    pub fn label(self) -> &'static str {
        match self {
            Topping::Cherry => "Cherry",
            Topping::Sprinkles => "Sprinkles",
            Topping::Star => "Star",
        }
    }
}

/// Complete specification for a customer's cake order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CakeSpec {
    pub pan: PanShape,
    pub batter: BatterFlavor,
    pub icing: IcingColor,
    pub topping: Topping,
}

impl CakeSpec {
    pub fn random() -> Self {
        let mut rng = crate::make_rng();
        Self {
            pan: PanShape::ALL[rng.gen_range(0..PanShape::ALL.len())],
            batter: BatterFlavor::ALL[rng.gen_range(0..BatterFlavor::ALL.len())],
            icing: IcingColor::ALL[rng.gen_range(0..IcingColor::ALL.len())],
            topping: Topping::ALL[rng.gen_range(0..Topping::ALL.len())],
        }
    }
}

/// Represents the player's cake currently moving along the conveyor belt.
#[derive(Debug, Clone, Copy, Default)]
pub struct CakeProgress {
    pub pan: Option<PanShape>,
    pub batter: Option<BatterFlavor>,
    pub icing: Option<IcingColor>,
    pub topping: Option<Topping>,
}

/// Visual drop falling from an overhead dispenser nozzle onto the cake.
#[derive(Debug, Clone, Copy)]
struct NozzleDrop {
    station: usize,
    color: Color,
    progress: f32,
}

/// Animated shipping box exiting the end of the conveyor belt after shipping.
#[derive(Debug, Clone, Copy)]
struct ShippingAnim {
    cake: CakeProgress,
    accepted: bool,
    timer: f32,
    duration: f32,
}

/// Owns all state for the Comfy Cakes bakery mini-game.
pub struct ComfyCakesGame {
    difficulty: Difficulty,
    target: CakeSpec,
    cake: CakeProgress,
    station: usize,
    cake_visual_station: f32,
    belt_phase: f32,
    score: i32,
    completed: u32,
    mistakes: u32,
    streak: u32,
    order_timer: f32,
    nozzle_drop: Option<NozzleDrop>,
    shipping_anim: Option<ShippingAnim>,
    feedback_msg: String,
    feedback_color: Color,
}

impl ComfyCakesGame {
    pub fn new(difficulty: Difficulty) -> Self {
        let intro = match difficulty {
            Difficulty::Beginner => "Beginner: Golden outlines highlight matching ingredients!",
            Difficulty::Intermediate => "Assemble all 4 layers to match Target Order, then ship!",
            Difficulty::Advanced => "Rush Shift: Finish each cake before the timer runs out!",
        };
        Self {
            difficulty,
            target: CakeSpec::random(),
            cake: CakeProgress::default(),
            station: 0,
            cake_visual_station: 0.0,
            belt_phase: 0.0,
            score: 0,
            completed: 0,
            mistakes: 0,
            streak: 0,
            order_timer: ADVANCED_ORDER_SECS,
            nozzle_drop: None,
            shipping_anim: None,
            feedback_msg: intro.to_owned(),
            feedback_color: Color::from_rgba(64, 54, 88, 255),
        }
    }

    fn move_station(&mut self, next: usize) {
        self.station = next.min(STATION_COUNT - 1);
    }

    fn apply_pan(&mut self, pan: PanShape) {
        self.cake.pan = Some(pan);
        self.nozzle_drop = Some(NozzleDrop {
            station: 0,
            color: Color::from_rgba(170, 178, 192, 255),
            progress: 0.0,
        });
        self.feedback_msg = format!("Placed {} pan! Advance to Station 2 ->", pan.label());
        self.feedback_color = Color::from_rgba(58, 108, 168, 255);
    }

    fn apply_batter(&mut self, batter: BatterFlavor) {
        if self.cake.pan.is_none() {
            self.feedback_msg = "Place a Pan at Station 1 first!".to_owned();
            self.feedback_color = Color::from_rgba(195, 70, 52, 255);
            return;
        }
        self.cake.batter = Some(batter);
        self.nozzle_drop = Some(NozzleDrop {
            station: 1,
            color: batter.color(),
            progress: 0.0,
        });
        self.feedback_msg = format!("Poured {} batter! Advance to Station 3 ->", batter.label());
        self.feedback_color = Color::from_rgba(58, 108, 168, 255);
    }

    fn apply_icing(&mut self, icing: IcingColor) {
        if self.cake.batter.is_none() {
            self.feedback_msg = "Pour Batter at Station 2 before adding icing!".to_owned();
            self.feedback_color = Color::from_rgba(195, 70, 52, 255);
            return;
        }
        self.cake.icing = Some(icing);
        self.nozzle_drop = Some(NozzleDrop {
            station: 2,
            color: icing.color(),
            progress: 0.0,
        });
        self.feedback_msg = format!("Frosted with {} icing! Advance to Station 4 ->", icing.label());
        self.feedback_color = Color::from_rgba(58, 108, 168, 255);
    }

    fn apply_topping(&mut self, topping: Topping) {
        if self.cake.icing.is_none() {
            self.feedback_msg = "Add Icing at Station 3 before adding a topping!".to_owned();
            self.feedback_color = Color::from_rgba(195, 70, 52, 255);
            return;
        }
        self.cake.topping = Some(topping);
        let drop_col = match topping {
            Topping::Cherry => Color::from_rgba(222, 34, 48, 255),
            Topping::Sprinkles => Color::from_rgba(248, 118, 184, 255),
            Topping::Star => Color::from_rgba(250, 202, 38, 255),
        };
        self.nozzle_drop = Some(NozzleDrop {
            station: 3,
            color: drop_col,
            progress: 0.0,
        });
        self.feedback_msg = format!("Added {}! Advance to Station 5 to Ship!", topping.label());
        self.feedback_color = Color::from_rgba(58, 108, 168, 255);
    }

    fn ship_cake(&mut self) {
        let mut issues: Vec<&str> = Vec::new();
        if self.cake.pan != Some(self.target.pan) {
            issues.push("Pan");
        }
        if self.cake.batter != Some(self.target.batter) {
            issues.push("Batter");
        }
        if self.cake.icing != Some(self.target.icing) {
            issues.push("Icing");
        }
        if self.cake.topping != Some(self.target.topping) {
            issues.push("Topping");
        }

        let accepted = issues.is_empty();
        if accepted {
            let speed_bonus = if self.difficulty == Difficulty::Advanced && self.order_timer > 10.0
            {
                25
            } else {
                0
            };
            let streak_bonus = (self.streak as i32) * 20;
            let earned = 100 + streak_bonus + speed_bonus;
            self.score += earned;
            self.completed += 1;
            self.streak += 1;
            self.feedback_msg = format!(
                "Perfect Cake! +{} pts (Streak x{})",
                earned, self.streak
            );
            self.feedback_color = Color::from_rgba(38, 148, 76, 255);
        } else {
            let penalty = if self.difficulty == Difficulty::Beginner {
                15
            } else {
                30
            };
            self.score -= penalty;
            self.mistakes += 1;
            self.streak = 0;
            self.feedback_msg = format!(
                "Order Mismatch! -{} pts (Check: {})",
                penalty,
                issues.join(", ")
            );
            self.feedback_color = Color::from_rgba(202, 56, 56, 255);
        }

        self.shipping_anim = Some(ShippingAnim {
            cake: self.cake,
            accepted,
            timer: 0.0,
            duration: 0.95,
        });

        self.target = CakeSpec::random();
        self.cake = CakeProgress::default();
        self.station = 0;
        self.cake_visual_station = -0.35;
        self.order_timer = ADVANCED_ORDER_SECS;
    }

    fn scrap_cake(&mut self) {
        self.cake = CakeProgress::default();
        self.station = 0;
        self.feedback_msg = "Cake scrapped! Fresh tray ready at Station 1.".to_owned();
        self.feedback_color = Color::from_rgba(148, 92, 42, 255);
    }

    /// Updates and renders Comfy Cakes for one frame. Returns `true` to return to menu.
    pub fn update_and_draw(&mut self) -> bool {
        let dt = get_frame_time().min(0.05);

        // Smoothly glide cake along the conveyor belt.
        let diff = self.station as f32 - self.cake_visual_station;
        if diff.abs() > 0.005 {
            self.cake_visual_station += diff * (10.0 * dt).min(1.0);
            self.belt_phase += diff.signum() * dt * 130.0;
        } else {
            self.cake_visual_station = self.station as f32;
            self.belt_phase += dt * 16.0;
        }

        // Update overhead nozzle drop animation.
        if let Some(mut drop_fx) = self.nozzle_drop {
            drop_fx.progress += dt * 3.4;
            if drop_fx.progress >= 1.0 {
                self.nozzle_drop = None;
            } else {
                self.nozzle_drop = Some(drop_fx);
            }
        }

        // Update shipping box exit animation.
        if let Some(mut ship) = self.shipping_anim {
            ship.timer += dt;
            if ship.timer >= ship.duration {
                self.shipping_anim = None;
            } else {
                self.shipping_anim = Some(ship);
            }
        }

        // Advanced mode: customer patience countdown per order.
        if self.difficulty == Difficulty::Advanced {
            self.order_timer = (self.order_timer - dt).max(0.0);
            if self.order_timer <= 0.0 {
                self.score -= 20;
                self.mistakes += 1;
                self.streak = 0;
                self.feedback_msg = "Order timed out! -20 pts. New customer arrived!".to_owned();
                self.feedback_color = Color::from_rgba(202, 56, 56, 255);
                self.target = CakeSpec::random();
                self.cake = CakeProgress::default();
                self.station = 0;
                self.order_timer = ADVANCED_ORDER_SECS;
            }
        }

        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.move_station(self.station + 1);
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.move_station(self.station.saturating_sub(1));
        }

        let sw = screen_width();
        let sh = screen_height();

        // Cozy bakery wall + checkered kitchen tile floor.
        let belt_y = (sh - 134.0).max(486.0);
        let floor_y = belt_y + 18.0;
        draw_wallpaper_bg(
            0.0,
            64.0,
            sw,
            floor_y - 64.0,
            Color::from_rgba(255, 244, 230, 255),
            Color::from_rgba(252, 234, 214, 255),
            40.0,
        );
        draw_checkered_tiles(
            0.0,
            floor_y,
            sw,
            sh - floor_y,
            34.0,
            Color::from_rgba(246, 232, 212, 255),
            Color::from_rgba(218, 178, 146, 255),
        );
        draw_wood_surface(
            0.0,
            floor_y - 12.0,
            sw,
            14.0,
            Color::from_rgba(168, 112, 68, 255),
            Color::from_rgba(132, 82, 46, 255),
        );

        if draw_top_bar(
            "Comfy Cakes",
            "Advance along the bakery line, apply all 4 layers, and ship matching cakes!",
            self.difficulty,
        ) {
            return true;
        }

        // --- Top HUD Row (y = 74..220): Target Card | Center Feedback | Scoreboard ---
        let row_y = 74.0;
        let row_h = 146.0;
        let card_w = (sw * 0.31).clamp(264.0, 320.0);
        let board_w = (sw * 0.30).clamp(254.0, 310.0);

        self.draw_target_order_card(18.0, row_y, card_w, row_h);
        self.draw_scoreboard(sw - board_w - 18.0, row_y, board_w, row_h);

        let mid_x = 18.0 + card_w + 12.0;
        let mid_w = (sw - board_w - 30.0 - mid_x).max(180.0);
        self.draw_feedback_plaque(mid_x, row_y, mid_w, row_h);

        // --- Horizontal Conveyor Belt & 5 Assembly Stations ---
        let belt_x = 28.0;
        let belt_w = sw - 56.0;
        let station_w = belt_w / STATION_COUNT as f32;
        let gantry_y = 232.0;

        self.draw_stations_and_nozzles(belt_x, gantry_y, belt_y, station_w);
        self.draw_conveyor_belt(belt_x, belt_y, belt_w);

        // Draw open shipping box at Station 5 (end of belt).
        let ship_box_x = belt_x + 4.5 * station_w;
        draw_open_shipping_box(ship_box_x, belt_y - 4.0);

        // Draw active cake sitting on the belt.
        let cake_cx = belt_x + (self.cake_visual_station + 0.5) * station_w;
        let cake_cy = belt_y - 36.0;
        draw_cake_tray(cake_cx, cake_cy, 1.0, &self.cake);

        // Draw falling dispenser drop from nozzle onto the cake.
        if let Some(drop_fx) = self.nozzle_drop {
            let nx = belt_x + (drop_fx.station as f32 + 0.5) * station_w;
            let start_y = 446.0;
            let end_y = cake_cy - 18.0;
            let dy = start_y + (end_y - start_y) * drop_fx.progress;
            draw_circle(nx, dy, 10.0, drop_fx.color);
            draw_ellipse(nx, dy - 8.0, 5.0, 12.0, 0.0, drop_fx.color);
        }

        // Draw animated closing shipping box gliding off the belt.
        if let Some(ship) = self.shipping_anim {
            let t = (ship.timer / ship.duration).clamp(0.0, 1.0);
            let bx = ship_box_x + t * 145.0;
            let by = belt_y - 10.0;
            draw_closed_shipping_box(bx, by, ship.accepted, t);
        }

        // --- Centered Bottom Conveyor Controls ---
        let ctrl_y = (sh - 56.0).max(belt_y + 58.0);
        let total_ctrl_w = 154.0 + 16.0 + 164.0 + 16.0 + 136.0;
        let ctrl_x = (sw - total_ctrl_w) * 0.5;

        if draw_button(
            ctrl_x,
            ctrl_y,
            154.0,
            40.0,
            "<- Prev (Left)",
            Color::from_rgba(112, 122, 172, 255),
            WHITE,
            17.0,
        ) {
            self.move_station(self.station.saturating_sub(1));
        }

        if draw_button(
            ctrl_x + 170.0,
            ctrl_y,
            164.0,
            40.0,
            "Next -> (Right)",
            Color::from_rgba(68, 162, 124, 255),
            WHITE,
            17.0,
        ) {
            self.move_station(self.station + 1);
        }

        if draw_button(
            ctrl_x + 350.0,
            ctrl_y,
            136.0,
            40.0,
            "Scrap Cake",
            Color::from_rgba(202, 98, 78, 255),
            WHITE,
            17.0,
        ) {
            self.scrap_cake();
        }

        false
    }

    fn draw_target_order_card(&self, x: f32, y: f32, w: f32, h: f32) {
        draw_rounded_panel(
            x,
            y,
            w,
            h,
            14.0,
            Color::from_rgba(255, 252, 244, 255),
            Color::from_rgba(136, 78, 46, 255),
            2.5,
        );
        draw_rounded_rect(x + 2.0, y + 2.0, w - 4.0, 28.0, 11.0, Color::from_rgba(226, 120, 66, 255));
        draw_text("TARGET ORDER", x + 12.0, y + 22.0, 18.0, WHITE);

        // Dark slate dish behind mini preview so Cream icing always pops clearly.
        draw_rounded_rect(
            x + 10.0,
            y + 36.0,
            116.0,
            h - 46.0,
            12.0,
            Color::from_rgba(76, 64, 104, 255),
        );
        let target_preview = CakeProgress {
            pan: Some(self.target.pan),
            batter: Some(self.target.batter),
            icing: Some(self.target.icing),
            topping: Some(self.target.topping),
        };
        draw_cake_tray(x + 68.0, y + 96.0, 0.66, &target_preview);

        let tx = x + 136.0;
        let rows = [
            ("Pan:", self.target.pan.label(), self.cake.pan == Some(self.target.pan)),
            (
                "Batter:",
                self.target.batter.label(),
                self.cake.batter == Some(self.target.batter),
            ),
            (
                "Icing:",
                self.target.icing.label(),
                self.cake.icing == Some(self.target.icing),
            ),
            (
                "Top:",
                self.target.topping.label(),
                self.cake.topping == Some(self.target.topping),
            ),
        ];

        for (i, (label, val, matched)) in rows.iter().enumerate() {
            let ry = y + 54.0 + i as f32 * 24.0;
            let text_col = if *matched {
                Color::from_rgba(36, 148, 72, 255)
            } else {
                Color::from_rgba(62, 52, 78, 255)
            };
            let prefix = if *matched { "[v] " } else { "" };
            draw_text(&format!("{}{} {}", prefix, label, val), tx, ry, 15.5, text_col);
        }
    }

    fn draw_feedback_plaque(&self, x: f32, y: f32, w: f32, h: f32) {
        draw_rounded_panel(
            x,
            y,
            w,
            h,
            14.0,
            Color::from_rgba(255, 252, 246, 255),
            Color::from_rgba(124, 102, 156, 255),
            2.2,
        );
        draw_rounded_rect(x + 2.0, y + 2.0, w - 4.0, 28.0, 11.0, Color::from_rgba(92, 128, 178, 255));
        draw_centered_text("BAKER STATUS", x + w * 0.5, y + 22.0, 17.0, WHITE);

        // Simple two-line word-wrap so feedback always fits cleanly inside the plaque.
        let (l1, l2) = wrap_two_lines(&self.feedback_msg, ((w - 20.0) / 8.5) as usize);
        draw_centered_text(&l1, x + w * 0.5, y + 60.0, 16.5, self.feedback_color);
        if !l2.is_empty() {
            draw_centered_text(&l2, x + w * 0.5, y + 82.0, 16.5, self.feedback_color);
        }

        if self.difficulty == Difficulty::Advanced {
            let bar_x = x + 16.0;
            let bar_w = w - 32.0;
            let bar_y = y + h - 38.0;
            let frac = (self.order_timer / ADVANCED_ORDER_SECS).clamp(0.0, 1.0);
            draw_rounded_rect(bar_x, bar_y, bar_w, 18.0, 8.0, Color::from_rgba(225, 218, 232, 255));
            let fill_col = if frac < 0.3 {
                Color::from_rgba(218, 62, 62, 255)
            } else {
                Color::from_rgba(68, 176, 108, 255)
            };
            draw_rounded_rect(bar_x, bar_y, (bar_w * frac).max(8.0), 18.0, 8.0, fill_col);
            draw_centered_text(
                &format!("Rush Timer: {:.0}s", self.order_timer.ceil()),
                x + w * 0.5,
                bar_y + 14.0,
                14.0,
                Color::from_rgba(35, 30, 48, 255),
            );
        } else {
            draw_centered_text(
                &format!("Active Station: {}", STATION_NAMES[self.station]),
                x + w * 0.5,
                y + h - 18.0,
                15.0,
                Color::from_rgba(95, 84, 118, 255),
            );
        }
    }

    fn draw_scoreboard(&mut self, x: f32, y: f32, w: f32, h: f32) {
        draw_rounded_panel(
            x,
            y,
            w,
            h,
            14.0,
            Color::from_rgba(255, 252, 244, 255),
            Color::from_rgba(74, 52, 112, 255),
            2.5,
        );
        draw_rounded_rect(x + 2.0, y + 2.0, w - 4.0, 28.0, 11.0, Color::from_rgba(94, 66, 142, 255));
        draw_text("BAKERY SCOREBOARD", x + 12.0, y + 22.0, 17.0, WHITE);

        draw_text(
            &format!("Score: {}", self.score),
            x + 14.0,
            y + 56.0,
            23.0,
            Color::from_rgba(54, 44, 82, 255),
        );
        draw_text(
            &format!("Shipped: {}  |  Mistakes: {}", self.completed, self.mistakes),
            x + 14.0,
            y + 82.0,
            15.5,
            Color::from_rgba(78, 70, 96, 255),
        );
        draw_text(
            &format!("Streak: x{}", self.streak),
            x + 14.0,
            y + 106.0,
            16.5,
            Color::from_rgba(40, 142, 78, 255),
        );

        if draw_button(
            x + w - 122.0,
            y + h - 42.0,
            108.0,
            32.0,
            "Reset Shift",
            Color::from_rgba(128, 92, 185, 255),
            WHITE,
            15.0,
        ) {
            *self = ComfyCakesGame::new(self.difficulty);
        }
    }

    fn draw_stations_and_dispensers_helper(&self, x: f32, nozzle_top_y: f32, w: f32, station: usize) {
        // Overhead metallic dispenser pipe & nozzle hanging cleanly below the dispenser box.
        let cx = x + w * 0.5;
        let is_active = self.station == station;
        let pipe_col = if is_active {
            Color::from_rgba(136, 146, 164, 255)
        } else {
            Color::from_rgba(162, 168, 180, 255)
        };
        if station < 4 {
            draw_rectangle(cx - 12.0, nozzle_top_y, 24.0, 22.0, pipe_col);
            draw_rectangle_lines(
                cx - 12.0,
                nozzle_top_y,
                24.0,
                22.0,
                1.8,
                Color::from_rgba(68, 74, 86, 255),
            );
            draw_triangle(
                Vec2::new(cx - 16.0, nozzle_top_y + 22.0),
                Vec2::new(cx + 16.0, nozzle_top_y + 22.0),
                Vec2::new(cx, nozzle_top_y + 38.0),
                Color::from_rgba(98, 106, 122, 255),
            );
        }
    }

    fn draw_stations_and_nozzles(&mut self, belt_x: f32, gantry_y: f32, belt_y: f32, station_w: f32) {
        let (mx, my) = mouse_position();
        let left_click = is_mouse_button_pressed(MouseButton::Left);
        let beginner_hints = self.difficulty == Difficulty::Beginner;

        // Horizontal overhead steel gantry beam connecting all 5 stations.
        draw_rectangle(
            belt_x + 12.0,
            gantry_y + 12.0,
            station_w * STATION_COUNT as f32 - 24.0,
            10.0,
            Color::from_rgba(122, 130, 148, 255),
        );

        for s in 0..STATION_COUNT {
            let sx = belt_x + s as f32 * station_w + 6.0;
            let sw_box = station_w - 12.0;
            let is_active = self.station == s;

            let sign_h = 34.0;
            let sign_hovered = point_in_rect(mx, my, sx, gantry_y, sw_box, sign_h);
            if sign_hovered && left_click {
                self.move_station(s);
            }

            let sign_bg = if is_active {
                Color::from_rgba(234, 124, 62, 255)
            } else if sign_hovered {
                Color::from_rgba(156, 142, 188, 255)
            } else {
                Color::from_rgba(118, 106, 148, 255)
            };
            draw_rounded_panel(
                sx,
                gantry_y,
                sw_box,
                sign_h,
                10.0,
                sign_bg,
                if is_active {
                    Color::from_rgba(255, 222, 112, 255)
                } else {
                    Color::from_rgba(58, 46, 78, 255)
                },
                if is_active { 2.8 } else { 1.8 },
            );
            draw_centered_text(STATION_NAMES[s], sx + sw_box * 0.5, gantry_y + 23.0, 16.0, WHITE);

            let disp_y = gantry_y + 42.0;
            let disp_h = (belt_y - disp_y - 108.0).clamp(112.0, 134.0);

            draw_rounded_rect(
                sx + 2.0,
                disp_y,
                sw_box - 4.0,
                disp_h,
                12.0,
                if is_active {
                    Color::from_rgba(255, 250, 240, 242)
                } else {
                    Color::from_rgba(238, 228, 218, 190)
                },
            );
            draw_rounded_rect_lines(
                sx + 2.0,
                disp_y,
                sw_box - 4.0,
                disp_h,
                12.0,
                if is_active { 2.2 } else { 1.2 },
                if is_active {
                    Color::from_rgba(222, 124, 68, 255)
                } else {
                    Color::from_rgba(182, 164, 152, 200)
                },
            );

            self.draw_stations_and_dispensers_helper(sx, disp_y + disp_h - 1.0, sw_box, s);

            if is_active {
                match s {
                    0 => {
                        for (i, &pan) in PanShape::ALL.iter().enumerate() {
                            let by = disp_y + 8.0 + i as f32 * 34.0;
                            let mut col = if self.cake.pan == Some(pan) {
                                Color::from_rgba(68, 172, 108, 255)
                            } else {
                                Color::from_rgba(88, 132, 198, 255)
                            };
                            if beginner_hints && pan == self.target.pan {
                                col = Color::from_rgba(234, 168, 48, 255);
                            }
                            if draw_button(
                                sx + 10.0,
                                by,
                                sw_box - 20.0,
                                28.0,
                                pan.label(),
                                col,
                                WHITE,
                                15.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_pan(pan);
                            }
                        }
                    }
                    1 => {
                        for (i, &batter) in BatterFlavor::ALL.iter().enumerate() {
                            let by = disp_y + 8.0 + i as f32 * 34.0;
                            let txt_col = if batter == BatterFlavor::Vanilla {
                                Color::from_rgba(54, 42, 28, 255)
                            } else {
                                WHITE
                            };
                            let label = if beginner_hints && batter == self.target.batter {
                                format!("* {} *", batter.label())
                            } else {
                                batter.label().to_owned()
                            };
                            if draw_button(
                                sx + 10.0,
                                by,
                                sw_box - 20.0,
                                28.0,
                                &label,
                                batter.color(),
                                txt_col,
                                15.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_batter(batter);
                            }
                        }
                    }
                    2 => {
                        for (i, &icing) in IcingColor::ALL.iter().enumerate() {
                            let by = disp_y + 6.0 + i as f32 * 26.0;
                            let txt_col = if icing == IcingColor::Cream {
                                Color::from_rgba(54, 42, 34, 255)
                            } else {
                                WHITE
                            };
                            let label = if beginner_hints && icing == self.target.icing {
                                format!("* {} *", icing.label())
                            } else {
                                icing.label().to_owned()
                            };
                            if draw_button(
                                sx + 10.0,
                                by,
                                sw_box - 20.0,
                                23.0,
                                &label,
                                icing.color(),
                                txt_col,
                                14.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_icing(icing);
                            }
                        }
                    }
                    3 => {
                        for (i, &topping) in Topping::ALL.iter().enumerate() {
                            let by = disp_y + 8.0 + i as f32 * 34.0;
                            let mut col = if self.cake.topping == Some(topping) {
                                Color::from_rgba(68, 172, 108, 255)
                            } else {
                                Color::from_rgba(212, 108, 144, 255)
                            };
                            if beginner_hints && topping == self.target.topping {
                                col = Color::from_rgba(234, 168, 48, 255);
                            }
                            if draw_button(
                                sx + 10.0,
                                by,
                                sw_box - 20.0,
                                28.0,
                                topping.label(),
                                col,
                                WHITE,
                                15.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_topping(topping);
                            }
                        }
                    }
                    4 => {
                        if draw_button(
                            sx + 10.0,
                            disp_y + 26.0,
                            sw_box - 20.0,
                            56.0,
                            "SHIP CAKE!",
                            Color::from_rgba(52, 174, 92, 255),
                            WHITE,
                            18.0,
                        ) || is_key_pressed(KeyCode::Enter)
                            || is_key_pressed(KeyCode::Space)
                        {
                            self.ship_cake();
                        }
                    }
                    _ => {}
                }
            } else {
                draw_centered_text(
                    "Click header",
                    sx + sw_box * 0.5,
                    disp_y + disp_h * 0.45,
                    14.0,
                    Color::from_rgba(132, 118, 138, 255),
                );
                draw_centered_text(
                    "to move here",
                    sx + sw_box * 0.5,
                    disp_y + disp_h * 0.62,
                    14.0,
                    Color::from_rgba(132, 118, 138, 255),
                );
            }
        }
    }

    fn draw_conveyor_belt(&self, x: f32, y: f32, w: f32) {
        // Metallic frame & belt body.
        draw_rounded_rect(x - 6.0, y - 3.0, w + 12.0, 38.0, 12.0, Color::from_rgba(134, 142, 158, 255));
        draw_rounded_rect(x, y, w, 32.0, 9.0, Color::from_rgba(68, 74, 86, 255));
        draw_rectangle(x + 6.0, y + 2.0, w - 12.0, 7.0, Color::from_rgba(104, 112, 128, 255));
        draw_rounded_rect_lines(x - 6.0, y - 3.0, w + 12.0, 38.0, 12.0, 2.5, Color::from_rgba(42, 46, 56, 255));

        // Animated belt treads.
        let spacing = 42.0;
        let offset = self.belt_phase.rem_euclid(spacing);
        let mut cx = x + 6.0 + offset;
        while cx < x + w - 8.0 {
            draw_line(
                cx,
                y + 7.0,
                cx,
                y + 29.0,
                2.5,
                Color::from_rgba(48, 52, 62, 255),
            );
            cx += spacing;
        }

        // Support legs & rotating metallic rollers underneath.
        let rollers = 8;
        let spin = self.belt_phase * 0.06;
        for i in 0..rollers {
            let rx = x + 28.0 + i as f32 * ((w - 56.0) / (rollers - 1) as f32);
            let ry = y + 40.0;
            draw_circle(rx, ry, 11.5, Color::from_rgba(174, 182, 196, 255));
            draw_circle_lines(rx, ry, 11.5, 2.0, Color::from_rgba(48, 52, 64, 255));
            // Rotating spokes inside each roller.
            draw_line(
                rx + spin.cos() * 8.0,
                ry + spin.sin() * 8.0,
                rx - spin.cos() * 8.0,
                ry - spin.sin() * 8.0,
                1.8,
                Color::from_rgba(68, 74, 88, 255),
            );
            draw_circle(rx, ry, 3.5, Color::from_rgba(52, 56, 68, 255));
        }
    }
}

fn wrap_two_lines(text: &str, max_chars: usize) -> (String, String) {
    let limit = max_chars.max(18);
    if text.len() <= limit {
        return (text.to_owned(), String::new());
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut l1 = String::new();
    let mut l2 = String::new();
    for w in words {
        if l1.len() + w.len() + 1 <= limit || l1.is_empty() {
            if !l1.is_empty() {
                l1.push(' ');
            }
            l1.push_str(w);
        } else {
            if !l2.is_empty() {
                l2.push(' ');
            }
            l2.push_str(w);
        }
    }
    (l1, l2)
}

fn number_key(idx: usize) -> KeyCode {
    match idx {
        0 => KeyCode::Key1,
        1 => KeyCode::Key2,
        2 => KeyCode::Key3,
        _ => KeyCode::Key4,
    }
}

/// Draws the stationary open shipping box waiting at Station 5.
fn draw_open_shipping_box(cx: f32, belt_top_y: f32) {
    let bx = cx - 54.0;
    let by = belt_top_y - 34.0;
    // Open back flaps.
    draw_polygon_flap(bx, by, bx + 20.0, by - 14.0, bx + 54.0, by, Color::from_rgba(218, 174, 118, 255));
    draw_polygon_flap(bx + 54.0, by, bx + 88.0, by - 14.0, bx + 108.0, by, Color::from_rgba(218, 174, 118, 255));
    // Box front wall.
    draw_rounded_rect(bx, by, 108.0, 38.0, 4.0, Color::from_rgba(196, 148, 92, 255));
    draw_rounded_rect_lines(bx, by, 108.0, 38.0, 4.0, 2.0, Color::from_rgba(112, 74, 38, 255));
    draw_centered_text("SHIP BOX", cx, by + 24.0, 14.0, Color::from_rgba(92, 56, 26, 255));
}

fn draw_polygon_flap(x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, col: Color) {
    draw_triangle(Vec2::new(x1, y1), Vec2::new(x2, y2), Vec2::new(x3, y3), col);
}

/// Draws the animated closed shipping box sliding off the end of the conveyor belt.
fn draw_closed_shipping_box(cx: f32, by: f32, accepted: bool, progress: f32) {
    let alpha = (1.0 - (progress - 0.65).max(0.0) / 0.35).clamp(0.0, 1.0);
    let bx = cx - 48.0;
    let top_y = by - 46.0;
    let box_col = Color::new(0.78, 0.58, 0.36, alpha);
    let lid_col = Color::new(0.86, 0.68, 0.44, alpha);
    let border = Color::new(0.42, 0.26, 0.14, alpha);

    draw_rounded_rect(bx, top_y, 96.0, 50.0, 5.0, box_col);
    draw_rounded_rect(bx - 3.0, top_y - 6.0, 102.0, 14.0, 4.0, lid_col);
    draw_rounded_rect_lines(bx, top_y, 96.0, 50.0, 5.0, 2.0, border);

    let (stamp, stamp_col) = if accepted {
        ("SHIPPED!", Color::new(0.18, 0.66, 0.32, alpha))
    } else {
        ("OOPS!", Color::new(0.80, 0.22, 0.22, alpha))
    };
    draw_centered_text(stamp, cx, top_y + 30.0, 16.0, stamp_col);
}

/// Renders a cake with layered 2.5D shading on a beveled metallic tray.
fn draw_cake_tray(cx: f32, cy: f32, scale: f32, cake: &CakeProgress) {
    // Soft belt shadow + metallic beveled tray.
    draw_ellipse(
        cx,
        cy + 30.0 * scale,
        56.0 * scale,
        9.0 * scale,
        0.0,
        Color::new(0.0, 0.0, 0.0, 0.22),
    );
    draw_rounded_rect(
        cx - 56.0 * scale,
        cy + 19.0 * scale,
        112.0 * scale,
        13.0 * scale,
        5.0 * scale,
        Color::from_rgba(198, 206, 218, 255),
    );
    draw_rectangle(
        cx - 50.0 * scale,
        cy + 20.0 * scale,
        100.0 * scale,
        4.0 * scale,
        Color::new(1.0, 1.0, 1.0, 0.45),
    );
    draw_rounded_rect_lines(
        cx - 56.0 * scale,
        cy + 19.0 * scale,
        112.0 * scale,
        13.0 * scale,
        5.0 * scale,
        1.8,
        Color::from_rgba(88, 96, 110, 255),
    );

    let Some(pan) = cake.pan else {
        draw_rounded_rect(
            cx - 38.0 * scale,
            cy + 2.0 * scale,
            76.0 * scale,
            16.0 * scale,
            5.0 * scale,
            Color::new(1.0, 1.0, 1.0, 0.72),
        );
        draw_centered_text(
            "Empty Tray",
            cx,
            cy + 14.0 * scale,
            13.5 * scale.max(0.85),
            Color::from_rgba(78, 70, 92, 255),
        );
        return;
    };

    let base_col = match cake.batter {
        Some(b) => b.color(),
        None => Color::from_rgba(162, 170, 184, 255),
    };
    let dark_shade = Color::new(
        (base_col.r * 0.78).max(0.0),
        (base_col.g * 0.78).max(0.0),
        (base_col.b * 0.78).max(0.0),
        1.0,
    );
    let rim_col = Color::from_rgba(88, 94, 108, 255);

    match pan {
        PanShape::Square => {
            // 2.5D shaded front & top.
            draw_rounded_rect(cx - 42.0 * scale, cy - 22.0 * scale, 84.0 * scale, 42.0 * scale, 6.0 * scale, dark_shade);
            draw_rounded_rect(cx - 42.0 * scale, cy - 26.0 * scale, 84.0 * scale, 18.0 * scale, 6.0 * scale, base_col);
            draw_rounded_rect_lines(cx - 42.0 * scale, cy - 26.0 * scale, 84.0 * scale, 46.0 * scale, 6.0 * scale, 2.2, rim_col);
        }
        PanShape::Circle => {
            draw_ellipse(cx, cy + 4.0 * scale, 44.0 * scale, 18.0 * scale, 0.0, dark_shade);
            draw_rectangle(cx - 44.0 * scale, cy - 18.0 * scale, 88.0 * scale, 22.0 * scale, dark_shade);
            draw_ellipse(cx, cy - 18.0 * scale, 44.0 * scale, 15.0 * scale, 0.0, base_col);
            draw_ellipse_lines(cx, cy - 18.0 * scale, 44.0 * scale, 15.0 * scale, 0.0, 2.0, rim_col);
        }
        PanShape::Heart => {
            let r = 20.0 * scale;
            // Lower extruded 2.5D shadow rim.
            draw_circle(cx - r * 0.85, cy - 4.0 * scale, r, dark_shade);
            draw_circle(cx + r * 0.85, cy - 4.0 * scale, r, dark_shade);
            draw_triangle(
                Vec2::new(cx - r * 1.82, cy + 2.0 * scale),
                Vec2::new(cx + r * 1.82, cy + 2.0 * scale),
                Vec2::new(cx, cy + 24.0 * scale),
                dark_shade,
            );
            // Upper bright layer.
            draw_circle(cx - r * 0.85, cy - 12.0 * scale, r, base_col);
            draw_circle(cx + r * 0.85, cy - 12.0 * scale, r, base_col);
            draw_triangle(
                Vec2::new(cx - r * 1.82, cy - 6.0 * scale),
                Vec2::new(cx + r * 1.82, cy - 6.0 * scale),
                Vec2::new(cx, cy + 17.0 * scale),
                base_col,
            );
        }
    }

    // Icing layer with scalloped drips.
    if let Some(icing) = cake.icing {
        let ic = icing.color();
        let ic_border = Color::from_rgba(88, 72, 82, 185);
        match pan {
            PanShape::Square => {
                draw_rounded_rect(cx - 44.0 * scale, cy - 30.0 * scale, 88.0 * scale, 16.0 * scale, 7.0 * scale, ic);
                for d in [-28.0, -10.0, 10.0, 28.0] {
                    draw_circle(cx + d * scale, cy - 14.0 * scale, 7.0 * scale, ic);
                }
                draw_rounded_rect_lines(cx - 44.0 * scale, cy - 30.0 * scale, 88.0 * scale, 16.0 * scale, 7.0 * scale, 1.5, ic_border);
            }
            PanShape::Circle => {
                draw_ellipse(cx, cy - 20.0 * scale, 45.0 * scale, 15.0 * scale, 0.0, ic);
                for d in [-28.0, -10.0, 10.0, 28.0] {
                    draw_circle(cx + d * scale, cy - 11.0 * scale, 7.5 * scale, ic);
                }
                draw_ellipse_lines(cx, cy - 20.0 * scale, 45.0 * scale, 15.0 * scale, 0.0, 1.5, ic_border);
            }
            PanShape::Heart => {
                let r = 18.0 * scale;
                draw_circle(cx - r * 0.85, cy - 15.0 * scale, r, ic);
                draw_circle(cx + r * 0.85, cy - 15.0 * scale, r, ic);
                draw_triangle(
                    Vec2::new(cx - r * 1.75, cy - 9.0 * scale),
                    Vec2::new(cx + r * 1.75, cy - 9.0 * scale),
                    Vec2::new(cx, cy + 13.0 * scale),
                    ic,
                );
            }
        }
    }

    // Topping on top of the icing.
    if let Some(topping) = cake.topping {
        let top_y = cy - 31.0 * scale;
        match topping {
            Topping::Cherry => {
                draw_circle(cx, top_y, 9.5 * scale, Color::from_rgba(222, 32, 48, 255));
                draw_circle(
                    cx - 2.6 * scale,
                    top_y - 2.8 * scale,
                    2.8 * scale,
                    Color::new(1.0, 1.0, 1.0, 0.72),
                );
                draw_circle_lines(cx, top_y, 9.5 * scale, 1.5, Color::from_rgba(128, 18, 28, 255));
                draw_line(
                    cx,
                    top_y - 8.0 * scale,
                    cx + 7.5 * scale,
                    top_y - 21.0 * scale,
                    2.2,
                    Color::from_rgba(68, 148, 52, 255),
                );
            }
            Topping::Sprinkles => {
                let colors = [RED, BLUE, GREEN, ORANGE, PURPLE];
                let offsets = [
                    (-22.0, 4.0),
                    (-10.0, -2.0),
                    (2.0, 6.0),
                    (14.0, -1.0),
                    (24.0, 5.0),
                ];
                for (i, &(ox, oy)) in offsets.iter().enumerate() {
                    let sx = cx + ox * scale;
                    let sy = top_y + 4.0 * scale + oy * scale;
                    draw_line(
                        sx - 4.0 * scale,
                        sy - 2.0 * scale,
                        sx + 4.0 * scale,
                        sy + 2.0 * scale,
                        3.5 * scale,
                        colors[i % colors.len()],
                    );
                }
            }
            Topping::Star => {
                let star_y = top_y - 2.0 * scale;
                let center = Vec2::new(cx, star_y);
                let mut verts = Vec::with_capacity(10);
                for i in 0..10 {
                    let angle =
                        -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let rad = if i % 2 == 0 {
                        13.5 * scale
                    } else {
                        6.2 * scale
                    };
                    verts.push(Vec2::new(
                        cx + angle.cos() * rad,
                        star_y + angle.sin() * rad,
                    ));
                }
                for i in 0..10 {
                    draw_triangle(
                        center,
                        verts[i],
                        verts[(i + 1) % 10],
                        Color::from_rgba(250, 200, 38, 255),
                    );
                }
            }
        }
    }
}
