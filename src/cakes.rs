use macroquad::prelude::*;
use rand::Rng;

use crate::{draw_button, draw_centered_text, draw_top_bar, point_in_rect};

const STATION_COUNT: usize = 5;
const STATION_NAMES: [&str; STATION_COUNT] = [
    "1. Pan",
    "2. Batter",
    "3. Icing",
    "4. Topping",
    "5. Ship!",
];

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
            BatterFlavor::Chocolate => Color::from_rgba(116, 68, 44, 255),
            BatterFlavor::Vanilla => Color::from_rgba(244, 224, 168, 255),
            BatterFlavor::Strawberry => Color::from_rgba(240, 146, 166, 255),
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
            IcingColor::Cream => Color::from_rgba(255, 250, 236, 255),
            IcingColor::Pink => Color::from_rgba(255, 138, 186, 255),
            IcingColor::Fudge => Color::from_rgba(82, 44, 28, 255),
            IcingColor::Blueberry => Color::from_rgba(104, 154, 236, 255),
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

/// Owns all state for the Comfy Cakes bakery mini-game.
pub struct ComfyCakesGame {
    target: CakeSpec,
    cake: CakeProgress,
    station: usize,
    /// Smoothly interpolated station index `[0.0, 4.0]` for sliding along the belt.
    cake_visual_station: f32,
    belt_phase: f32,
    score: i32,
    completed: u32,
    mistakes: u32,
    streak: u32,
    feedback_msg: String,
    feedback_color: Color,
}

impl ComfyCakesGame {
    pub fn new() -> Self {
        Self {
            target: CakeSpec::random(),
            cake: CakeProgress::default(),
            station: 0,
            cake_visual_station: 0.0,
            belt_phase: 0.0,
            score: 0,
            completed: 0,
            mistakes: 0,
            streak: 0,
            feedback_msg: "Match the Target Order on the top-left, then ship at Station 5!"
                .to_owned(),
            feedback_color: Color::from_rgba(70, 60, 90, 255),
        }
    }

    fn move_station(&mut self, next: usize) {
        self.station = next.min(STATION_COUNT - 1);
    }

    fn apply_pan(&mut self, pan: PanShape) {
        self.cake.pan = Some(pan);
        self.feedback_msg = format!("Placed {} pan! Advance to Batter ->", pan.label());
        self.feedback_color = Color::from_rgba(65, 110, 165, 255);
    }

    fn apply_batter(&mut self, batter: BatterFlavor) {
        if self.cake.pan.is_none() {
            self.feedback_msg = "Choose a Pan at Station 1 first!".to_owned();
            self.feedback_color = Color::from_rgba(195, 75, 55, 255);
            return;
        }
        self.cake.batter = Some(batter);
        self.feedback_msg = format!("Poured {} batter! Advance to Icing ->", batter.label());
        self.feedback_color = Color::from_rgba(65, 110, 165, 255);
    }

    fn apply_icing(&mut self, icing: IcingColor) {
        if self.cake.batter.is_none() {
            self.feedback_msg = "Pour Batter at Station 2 before adding icing!".to_owned();
            self.feedback_color = Color::from_rgba(195, 75, 55, 255);
            return;
        }
        self.cake.icing = Some(icing);
        self.feedback_msg = format!("Frosted with {} icing! Advance to Topping ->", icing.label());
        self.feedback_color = Color::from_rgba(65, 110, 165, 255);
    }

    fn apply_topping(&mut self, topping: Topping) {
        if self.cake.icing.is_none() {
            self.feedback_msg = "Add Icing at Station 3 before adding a topping!".to_owned();
            self.feedback_color = Color::from_rgba(195, 75, 55, 255);
            return;
        }
        self.cake.topping = Some(topping);
        self.feedback_msg = format!("Added {} topping! Advance to Station 5 to Ship!", topping.label());
        self.feedback_color = Color::from_rgba(65, 110, 165, 255);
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

        if issues.is_empty() {
            let bonus = (self.streak as i32) * 20;
            let earned = 100 + bonus;
            self.score += earned;
            self.completed += 1;
            self.streak += 1;
            self.feedback_msg = if bonus > 0 {
                format!("Perfect Cake! +{} pts (Streak x{}!)", earned, self.streak)
            } else {
                format!("Perfect Cake! +{} pts!", earned)
            };
            self.feedback_color = Color::from_rgba(40, 152, 78, 255);
        } else {
            self.score -= 30;
            self.mistakes += 1;
            self.streak = 0;
            self.feedback_msg = format!(
                "Order Mismatch! -30 pts (Wrong/Missing: {})",
                issues.join(", ")
            );
            self.feedback_color = Color::from_rgba(205, 58, 58, 255);
        }

        // Reset conveyor to Station 1 with a fresh customer order.
        self.target = CakeSpec::random();
        self.cake = CakeProgress::default();
        self.station = 0;
    }

    fn scrap_cake(&mut self) {
        self.cake = CakeProgress::default();
        self.station = 0;
        self.feedback_msg = "Cake scrapped! Starting over at Station 1.".to_owned();
        self.feedback_color = Color::from_rgba(145, 95, 45, 255);
    }

    /// Updates and renders Comfy Cakes for one frame. Returns `true` to return to menu.
    pub fn update_and_draw(&mut self) -> bool {
        let dt = get_frame_time().min(0.05);

        // Smoothly glide cake along the conveyor belt toward the active station.
        let diff = self.station as f32 - self.cake_visual_station;
        if diff.abs() > 0.005 {
            self.cake_visual_station += diff * (10.0 * dt).min(1.0);
            self.belt_phase += diff.signum() * dt * 120.0;
        } else {
            self.cake_visual_station = self.station as f32;
            self.belt_phase += dt * 14.0;
        }

        // Keyboard navigation along the conveyor belt.
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.move_station(self.station + 1);
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.move_station(self.station.saturating_sub(1));
        }

        clear_background(Color::from_rgba(255, 244, 232, 255));

        if draw_top_bar(
            "Comfy Cakes",
            "Move along the conveyor belt, apply each layer, and ship matching cakes!",
        ) {
            return true;
        }

        let sw = screen_width();
        let sh = screen_height();

        // Cozy bakery wall wainscot background.
        draw_rectangle(
            0.0,
            sh * 0.52,
            sw,
            sh * 0.48,
            Color::from_rgba(246, 224, 198, 255),
        );
        draw_line(0.0, sh * 0.52, sw, sh * 0.52, 4.0, Color::from_rgba(196, 148, 108, 255));

        // --- Top-Left Target Order Card ---
        self.draw_target_order_card(20.0, 78.0);

        // --- Top-Right Scoreboard ---
        self.draw_scoreboard(sw - 340.0, 78.0, 320.0);

        // --- Center Feedback Banner ---
        draw_centered_text(
            &self.feedback_msg,
            sw * 0.5,
            262.0,
            20.0,
            self.feedback_color,
        );

        // --- Horizontal Conveyor Belt & 5 Stations ---
        let belt_x = 36.0;
        let belt_w = sw - 72.0;
        let belt_y = (sh * 0.62).max(425.0);
        let station_w = belt_w / STATION_COUNT as f32;

        self.draw_stations_and_dispensers(belt_x, belt_y, station_w);
        self.draw_conveyor_belt(belt_x, belt_y, belt_w);

        // Draw active cake sitting on the conveyor belt at `cake_visual_station`.
        let cake_cx = belt_x + (self.cake_visual_station + 0.5) * station_w;
        let cake_cy = belt_y - 34.0;
        draw_cake_tray(cake_cx, cake_cy, 1.0, &self.cake);

        // --- Bottom Conveyor Movement Controls ---
        let ctrl_y = (belt_y + 84.0).min(sh - 62.0);
        if draw_button(
            sw * 0.5 - 290.0,
            ctrl_y,
            150.0,
            44.0,
            "<- Prev (Left)",
            Color::from_rgba(118, 128, 175, 255),
            WHITE,
            18.0,
        ) {
            self.move_station(self.station.saturating_sub(1));
        }

        if draw_button(
            sw * 0.5 - 120.0,
            ctrl_y,
            170.0,
            44.0,
            "Next -> (Right)",
            Color::from_rgba(74, 162, 128, 255),
            WHITE,
            18.0,
        ) {
            self.move_station(self.station + 1);
        }

        if draw_button(
            sw * 0.5 + 70.0,
            ctrl_y,
            145.0,
            44.0,
            "Scrap Cake",
            Color::from_rgba(202, 102, 82, 255),
            WHITE,
            18.0,
        ) {
            self.scrap_cake();
        }

        false
    }

    fn draw_target_order_card(&self, x: f32, y: f32) {
        let w = 330.0;
        let h = 166.0;

        draw_rectangle(x + 4.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.16));
        draw_rectangle(x, y, w, h, Color::from_rgba(255, 253, 246, 255));
        draw_rectangle(x, y, w, 32.0, Color::from_rgba(226, 122, 68, 255));
        draw_rectangle_lines(x, y, w, h, 2.5, Color::from_rgba(130, 74, 46, 255));

        draw_text("TARGET ORDER", x + 12.0, y + 22.0, 20.0, WHITE);

        // Mini visual preview of the target cake on the left side of the order card.
        let target_preview = CakeProgress {
            pan: Some(self.target.pan),
            batter: Some(self.target.batter),
            icing: Some(self.target.icing),
            topping: Some(self.target.topping),
        };
        draw_cake_tray(x + 76.0, y + 106.0, 0.72, &target_preview);

        // Explicit text checklist on the right side of the order card.
        let tx = x + 150.0;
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
            let ry = y + 58.0 + i as f32 * 26.0;
            let text_col = if *matched {
                Color::from_rgba(38, 148, 72, 255)
            } else {
                Color::from_rgba(65, 55, 75, 255)
            };
            draw_text(&format!("{} {}", label, val), tx, ry, 18.0, text_col);
        }
    }

    fn draw_scoreboard(&mut self, x: f32, y: f32, w: f32) {
        let h = 166.0;
        draw_rectangle(x + 4.0, y + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.16));
        draw_rectangle(x, y, w, h, Color::from_rgba(255, 253, 246, 255));
        draw_rectangle(x, y, w, 32.0, Color::from_rgba(92, 66, 138, 255));
        draw_rectangle_lines(x, y, w, h, 2.5, Color::from_rgba(64, 48, 96, 255));

        draw_text("BAKERY SCOREBOARD", x + 12.0, y + 22.0, 19.0, WHITE);

        draw_text(
            &format!("Score: {}", self.score),
            x + 16.0,
            y + 62.0,
            24.0,
            Color::from_rgba(55, 45, 80, 255),
        );
        draw_text(
            &format!("Orders Shipped: {}   |   Mistakes: {}", self.completed, self.mistakes),
            x + 16.0,
            y + 92.0,
            17.0,
            Color::from_rgba(80, 72, 95, 255),
        );
        draw_text(
            &format!("Perfect Streak: {}", self.streak),
            x + 16.0,
            y + 116.0,
            18.0,
            Color::from_rgba(45, 138, 82, 255),
        );

        if draw_button(
            x + w - 126.0,
            y + 122.0,
            110.0,
            32.0,
            "Reset Shift",
            Color::from_rgba(128, 92, 185, 255),
            WHITE,
            16.0,
        ) {
            *self = ComfyCakesGame::new();
        }
    }

    fn draw_stations_and_dispensers(&mut self, belt_x: f32, belt_y: f32, station_w: f32) {
        let (mx, my) = mouse_position();
        let left_click = is_mouse_button_pressed(MouseButton::Left);

        for s in 0..STATION_COUNT {
            let sx = belt_x + s as f32 * station_w + 6.0;
            let sw_box = station_w - 12.0;
            let is_active = self.station == s;

            // Clickable station header sign above each section of the belt.
            let sign_y = belt_y - 200.0;
            let sign_h = 34.0;
            let sign_hovered = point_in_rect(mx, my, sx, sign_y, sw_box, sign_h);
            if sign_hovered && left_click {
                self.move_station(s);
            }

            let sign_bg = if is_active {
                Color::from_rgba(235, 128, 66, 255)
            } else if sign_hovered {
                Color::from_rgba(165, 150, 195, 255)
            } else {
                Color::from_rgba(125, 112, 155, 255)
            };
            draw_rectangle(sx, sign_y, sw_box, sign_h, sign_bg);
            draw_rectangle_lines(
                sx,
                sign_y,
                sw_box,
                sign_h,
                if is_active { 3.0 } else { 1.5 },
                Color::from_rgba(55, 42, 75, 255),
            );
            draw_centered_text(STATION_NAMES[s], sx + sw_box * 0.5, sign_y + 23.0, 17.0, WHITE);

            // Dispenser buttons only interactive when the cake is at that station.
            let disp_y = sign_y + 42.0;
            if is_active {
                match s {
                    0 => {
                        for (i, &pan) in PanShape::ALL.iter().enumerate() {
                            let by = disp_y + i as f32 * 34.0;
                            let col = if self.cake.pan == Some(pan) {
                                Color::from_rgba(72, 168, 108, 255)
                            } else {
                                Color::from_rgba(92, 134, 198, 255)
                            };
                            if draw_button(sx + 8.0, by, sw_box - 16.0, 29.0, pan.label(), col, WHITE, 16.0)
                                || is_key_pressed(number_key(i))
                            {
                                self.apply_pan(pan);
                            }
                        }
                    }
                    1 => {
                        for (i, &batter) in BatterFlavor::ALL.iter().enumerate() {
                            let by = disp_y + i as f32 * 34.0;
                            let txt_col = if batter == BatterFlavor::Vanilla {
                                BLACK
                            } else {
                                WHITE
                            };
                            if draw_button(
                                sx + 8.0,
                                by,
                                sw_box - 16.0,
                                29.0,
                                batter.label(),
                                batter.color(),
                                txt_col,
                                16.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_batter(batter);
                            }
                        }
                    }
                    2 => {
                        for (i, &icing) in IcingColor::ALL.iter().enumerate() {
                            let by = disp_y + i as f32 * 28.0;
                            let txt_col = if icing == IcingColor::Cream {
                                BLACK
                            } else {
                                WHITE
                            };
                            if draw_button(
                                sx + 8.0,
                                by,
                                sw_box - 16.0,
                                24.0,
                                icing.label(),
                                icing.color(),
                                txt_col,
                                15.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_icing(icing);
                            }
                        }
                    }
                    3 => {
                        for (i, &topping) in Topping::ALL.iter().enumerate() {
                            let by = disp_y + i as f32 * 34.0;
                            let col = if self.cake.topping == Some(topping) {
                                Color::from_rgba(72, 168, 108, 255)
                            } else {
                                Color::from_rgba(215, 118, 148, 255)
                            };
                            if draw_button(
                                sx + 8.0,
                                by,
                                sw_box - 16.0,
                                29.0,
                                topping.label(),
                                col,
                                WHITE,
                                16.0,
                            ) || is_key_pressed(number_key(i))
                            {
                                self.apply_topping(topping);
                            }
                        }
                    }
                    4 => {
                        if draw_button(
                            sx + 6.0,
                            disp_y + 18.0,
                            sw_box - 12.0,
                            52.0,
                            "SHIP CAKE!",
                            Color::from_rgba(52, 172, 92, 255),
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
                    disp_y + 38.0,
                    14.0,
                    Color::from_rgba(140, 128, 145, 255),
                );
                draw_centered_text(
                    "to move here",
                    sx + sw_box * 0.5,
                    disp_y + 56.0,
                    14.0,
                    Color::from_rgba(140, 128, 145, 255),
                );
            }
        }
    }

    fn draw_conveyor_belt(&self, x: f32, y: f32, w: f32) {
        // Belt body.
        draw_rectangle(x, y, w, 34.0, Color::from_rgba(78, 84, 96, 255));
        draw_rectangle(x, y, w, 8.0, Color::from_rgba(110, 118, 134, 255));
        draw_rectangle_lines(x, y, w, 34.0, 2.5, Color::from_rgba(40, 44, 52, 255));

        // Animated moving belt cleats.
        let spacing = 44.0;
        let offset = self.belt_phase.rem_euclid(spacing);
        let mut cx = x + offset;
        while cx < x + w - 4.0 {
            draw_line(
                cx,
                y + 8.0,
                cx,
                y + 32.0,
                2.5,
                Color::from_rgba(55, 60, 70, 255),
            );
            cx += spacing;
        }

        // Support legs & rollers underneath.
        let rollers = 7;
        for i in 0..rollers {
            let rx = x + 28.0 + i as f32 * ((w - 56.0) / (rollers - 1) as f32);
            draw_circle(rx, y + 42.0, 11.0, Color::from_rgba(165, 172, 185, 255));
            draw_circle_lines(rx, y + 42.0, 11.0, 2.0, Color::from_rgba(55, 60, 70, 255));
            draw_circle(rx, y + 42.0, 3.5, Color::from_rgba(55, 60, 70, 255));
        }
    }
}

fn number_key(idx: usize) -> KeyCode {
    match idx {
        0 => KeyCode::Key1,
        1 => KeyCode::Key2,
        2 => KeyCode::Key3,
        _ => KeyCode::Key4,
    }
}

/// Renders a cake on a baking tray with whatever layers have been applied so far.
fn draw_cake_tray(cx: f32, cy: f32, scale: f32, cake: &CakeProgress) {
    // Silver baking tray.
    draw_rectangle(
        cx - 56.0 * scale,
        cy + 20.0 * scale,
        112.0 * scale,
        12.0 * scale,
        Color::from_rgba(195, 202, 214, 255),
    );
    draw_rectangle_lines(
        cx - 56.0 * scale,
        cy + 20.0 * scale,
        112.0 * scale,
        12.0 * scale,
        2.0,
        Color::from_rgba(95, 102, 115, 255),
    );

    let Some(pan) = cake.pan else {
        draw_centered_text(
            "Empty Tray",
            cx,
            cy + 10.0 * scale,
            15.0 * scale.max(0.8),
            Color::from_rgba(120, 110, 125, 255),
        );
        return;
    };

    // Base pan fill: either poured batter color or empty metallic tin.
    let body_color = match cake.batter {
        Some(b) => b.color(),
        None => Color::from_rgba(155, 162, 174, 255),
    };
    let rim_color = Color::from_rgba(95, 100, 114, 255);

    match pan {
        PanShape::Square => {
            draw_rectangle(
                cx - 40.0 * scale,
                cy - 22.0 * scale,
                80.0 * scale,
                42.0 * scale,
                body_color,
            );
            draw_rectangle_lines(
                cx - 40.0 * scale,
                cy - 22.0 * scale,
                80.0 * scale,
                42.0 * scale,
                2.5,
                rim_color,
            );
        }
        PanShape::Circle => {
            draw_ellipse(
                cx,
                cy + 2.0 * scale,
                44.0 * scale,
                22.0 * scale,
                0.0,
                body_color,
            );
            draw_rectangle(
                cx - 44.0 * scale,
                cy - 18.0 * scale,
                88.0 * scale,
                20.0 * scale,
                body_color,
            );
            draw_ellipse(
                cx,
                cy - 18.0 * scale,
                44.0 * scale,
                14.0 * scale,
                0.0,
                body_color,
            );
            draw_ellipse_lines(
                cx,
                cy - 18.0 * scale,
                44.0 * scale,
                14.0 * scale,
                0.0,
                2.2,
                rim_color,
            );
        }
        PanShape::Heart => {
            let r = 20.0 * scale;
            draw_circle(cx - r * 0.85, cy - 10.0 * scale, r, body_color);
            draw_circle(cx + r * 0.85, cy - 10.0 * scale, r, body_color);
            draw_triangle(
                Vec2::new(cx - r * 1.82, cy - 4.0 * scale),
                Vec2::new(cx + r * 1.82, cy - 4.0 * scale),
                Vec2::new(cx, cy + 20.0 * scale),
                body_color,
            );
            draw_circle_lines(cx - r * 0.85, cy - 10.0 * scale, r, 1.8, rim_color);
            draw_circle_lines(cx + r * 0.85, cy - 10.0 * scale, r, 1.8, rim_color);
        }
    }

    // Icing layer on top of the cake.
    if let Some(icing) = cake.icing {
        let ic = icing.color();
        match pan {
            PanShape::Square => {
                draw_rectangle(
                    cx - 42.0 * scale,
                    cy - 28.0 * scale,
                    84.0 * scale,
                    16.0 * scale,
                    ic,
                );
                draw_rectangle_lines(
                    cx - 42.0 * scale,
                    cy - 28.0 * scale,
                    84.0 * scale,
                    16.0 * scale,
                    1.5,
                    Color::from_rgba(90, 75, 85, 180),
                );
            }
            PanShape::Circle => {
                draw_ellipse(
                    cx,
                    cy - 20.0 * scale,
                    45.0 * scale,
                    15.0 * scale,
                    0.0,
                    ic,
                );
                draw_ellipse_lines(
                    cx,
                    cy - 20.0 * scale,
                    45.0 * scale,
                    15.0 * scale,
                    0.0,
                    1.5,
                    Color::from_rgba(90, 75, 85, 180),
                );
            }
            PanShape::Heart => {
                let r = 18.0 * scale;
                draw_circle(cx - r * 0.85, cy - 14.0 * scale, r, ic);
                draw_circle(cx + r * 0.85, cy - 14.0 * scale, r, ic);
                draw_triangle(
                    Vec2::new(cx - r * 1.75, cy - 8.0 * scale),
                    Vec2::new(cx + r * 1.75, cy - 8.0 * scale),
                    Vec2::new(cx, cy + 14.0 * scale),
                    ic,
                );
            }
        }
    }

    // Topping on top of the icing.
    if let Some(topping) = cake.topping {
        let top_y = cy - 30.0 * scale;
        match topping {
            Topping::Cherry => {
                draw_circle(cx, top_y, 9.0 * scale, Color::from_rgba(220, 32, 48, 255));
                draw_circle(cx - 2.5 * scale, top_y - 2.5 * scale, 2.5 * scale, Color::new(1.0, 1.0, 1.0, 0.7));
                draw_line(
                    cx,
                    top_y - 8.0 * scale,
                    cx + 7.0 * scale,
                    top_y - 20.0 * scale,
                    2.0,
                    Color::from_rgba(70, 145, 55, 255),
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
                        13.0 * scale
                    } else {
                        6.0 * scale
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
