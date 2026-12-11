use crate::game::{
    format_rubles, AnswerPhase, GameState, Outcome, Screen, OPTION_LABELS, PRIZE_LADDER,
    SAFE_HAVENS,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Key, Layout,
    Margin, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};
use std::f32::consts::TAU;
use std::time::Duration;

// Classic Russian TV-show Millionaire palette (deep studio navy, pure black boxes, silver borders, gold accents)
const STUDIO_BLUE: Color32 = Color32::from_rgb(7, 46, 92);
const STUDIO_BLUE_DARK: Color32 = Color32::from_rgb(4, 28, 60);
const BOX_BLACK: Color32 = Color32::from_rgb(0, 0, 0);
const BOX_HOVER: Color32 = Color32::from_rgb(16, 36, 68);
const SILVER_BORDER: Color32 = Color32::from_rgb(154, 182, 214);
const SILVER_DIM: Color32 = Color32::from_rgb(78, 98, 124);
const GOLD: Color32 = Color32::from_rgb(245, 188, 36);
const GOLD_BAR: Color32 = Color32::from_rgb(246, 192, 42);
const GOLD_DIM: Color32 = Color32::from_rgb(150, 118, 38);
const TEXT_WHITE: Color32 = Color32::from_rgb(246, 248, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(165, 186, 212);
const LOCKED_ORANGE: Color32 = Color32::from_rgb(235, 146, 24);
const CORRECT_GREEN: Color32 = Color32::from_rgb(32, 168, 76);
const WRONG_RED: Color32 = Color32::from_rgb(208, 44, 52);

pub struct MillionaireApp {
    state: GameState,
}

impl MillionaireApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);
        configure_visuals(&cc.egui_ctx);
        Self {
            state: GameState::new(),
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        if self.state.screen != Screen::Playing {
            return;
        }
        ctx.input(|i| {
            if matches!(self.state.phase, AnswerPhase::Waiting) {
                if i.key_pressed(Key::Num1) || i.key_pressed(Key::A) {
                    self.state.select_answer(0);
                } else if i.key_pressed(Key::Num2) || i.key_pressed(Key::B) {
                    self.state.select_answer(1);
                } else if i.key_pressed(Key::Num3) || i.key_pressed(Key::C) {
                    self.state.select_answer(2);
                } else if i.key_pressed(Key::Num4) || i.key_pressed(Key::D) {
                    self.state.select_answer(3);
                }
            } else if matches!(self.state.phase, AnswerPhase::Revealed { .. })
                && (i.key_pressed(Key::Enter) || i.key_pressed(Key::Space))
            {
                self.state.proceed_after_reveal();
            }
        });
    }

    fn render_start_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(STUDIO_BLUE).inner_margin(Margin::same(28)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(16.0);
                    let (logo_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(132.0), Sense::hover());
                    paint_millionaire_logo(ui.painter(), logo_rect.center(), 62.0);

                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("КТО ХОЧЕТ СТАТЬ МИЛЛИОНЕРОМ?")
                            .size(32.0)
                            .strong()
                            .color(TEXT_WHITE),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Базовое программирование · База из 400 вопросов")
                            .size(18.0)
                            .strong()
                            .color(GOLD),
                    );

                    ui.add_space(22.0);

                    Frame::new()
                        .fill(BOX_BLACK)
                        .stroke(Stroke::new(1.5, SILVER_BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(22))
                        .show(ui, |ui| {
                            ui.set_max_width(680.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Правила игры")
                                        .size(18.0)
                                        .strong()
                                        .color(GOLD),
                                );
                                ui.add_space(8.0);
                                let rules = [
                                    "• 15 вопросов возрастающей сложности из базы 400 вопросов (5 лёгких, 5 средних, 5 сложных).",
                                    "• Главный приз — 3 000 000 ₽. Несгораемые суммы: 5 000 ₽ (вопрос 5) и 100 000 ₽ (вопрос 10).",
                                    "• Три классические подсказки: «50/50», «Звонок другу» и «Помощь зала».",
                                    "• После любого верного ответа можно нажать «Беру деньги!» и забрать выигрыш.",
                                    "• Управление: клик мышью или клавиши 1–4 (A–D), Enter/Пробел — далее.",
                                ];
                                for r in rules {
                                    ui.label(RichText::new(r).size(15.0).color(TEXT_WHITE));
                                    ui.add_space(4.0);
                                }
                            });
                        });

                    ui.add_space(24.0);

                    let start_btn = egui::Button::new(
                        RichText::new("НАЧАТЬ ИГРУ")
                            .size(21.0)
                            .strong()
                            .color(BOX_BLACK),
                    )
                    .fill(GOLD_BAR)
                    .stroke(Stroke::new(2.0, TEXT_WHITE))
                    .corner_radius(CornerRadius::same(8))
                    .min_size(Vec2::new(270.0, 52.0));

                    if ui.add(start_btn).clicked() {
                        self.state.start_new_game();
                    }

                    if self.state.games_played > 0 {
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new(format!(
                                "Сыграно игр: {}   |   Лучший выигрыш: {}",
                                self.state.games_played,
                                format_rubles(self.state.best_prize)
                            ))
                            .size(15.0)
                            .color(GOLD),
                        );
                    }
                });
            });
    }

    fn render_playing_screen(&mut self, ctx: &egui::Context) {
        // Right sidebar: Studio header badge + Black Prize Ladder box
        egui::SidePanel::right("prize_ladder_panel")
            .resizable(false)
            .exact_width(245.0)
            .frame(
                Frame::new()
                    .fill(STUDIO_BLUE)
                    .inner_margin(Margin {
                        left: 6,
                        right: 14,
                        top: 10,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| {
                self.render_right_column(ui);
            });

        // Main studio area
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(STUDIO_BLUE)
                    .inner_margin(Margin {
                        left: 16,
                        right: 10,
                        top: 10,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| {
                self.render_top_emblems_bar(ui);
                ui.add_space(10.0);
                self.render_question_and_answers(ui);
            });
    }

    fn render_right_column(&self, ui: &mut egui::Ui) {
        // Top-right studio badge aligned with the top emblem bar
        let (badge_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 102.0), Sense::hover());
        paint_studio_host_badge(
            ui.painter(),
            badge_rect,
            self.state.current_index + 1,
            self.state.guaranteed_prize(),
        );

        ui.add_space(10.0);

        // Classic pure-black Prize Ladder frame with silver border
        Frame::new()
            .fill(BOX_BLACK)
            .stroke(Stroke::new(1.5, SILVER_BORDER))
            .corner_radius(CornerRadius::same(2))
            .inner_margin(Margin::symmetric(8, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for idx in (0..PRIZE_LADDER.len()).rev() {
                    let is_current = idx == self.state.current_index;
                    let is_passed = idx < self.state.answered_correctly_in_run;
                    let is_safe = SAFE_HAVENS.contains(&idx) || idx == PRIZE_LADDER.len() - 1;

                    let row_h = 30.0;
                    let (row_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), row_h),
                        Sense::hover(),
                    );

                    if is_current {
                        ui.painter().rect_filled(
                            row_rect,
                            CornerRadius::same(2),
                            GOLD_BAR,
                        );
                    }

                    let num_color = if is_current {
                        BOX_BLACK
                    } else if is_safe {
                        TEXT_WHITE
                    } else {
                        GOLD
                    };

                    let amt_color = if is_current {
                        BOX_BLACK
                    } else if is_safe {
                        TEXT_WHITE
                    } else {
                        GOLD
                    };

                    // Left: level number
                    let num_pos = Pos2::new(row_rect.min.x + 28.0, row_rect.center().y);
                    ui.painter().text(
                        num_pos,
                        egui::Align2::RIGHT_CENTER,
                        format!("{}", idx + 1),
                        egui::FontId::proportional(16.0),
                        num_color,
                    );

                    // Diamond marker for active or passed rows
                    if is_current || is_passed {
                        let dot_center = Pos2::new(row_rect.min.x + 44.0, row_rect.center().y);
                        let dot_color = if is_current { TEXT_WHITE } else { GOLD_DIM };
                        let r = 3.5;
                        ui.painter().add(egui::Shape::convex_polygon(
                            vec![
                                Pos2::new(dot_center.x, dot_center.y - r),
                                Pos2::new(dot_center.x + r, dot_center.y),
                                Pos2::new(dot_center.x, dot_center.y + r),
                                Pos2::new(dot_center.x - r, dot_center.y),
                            ],
                            dot_color,
                            Stroke::NONE,
                        ));
                    }

                    // Right: formatted prize (comma-separated classic look)
                    let amt_pos = Pos2::new(row_rect.min.x + 60.0, row_rect.center().y);
                    ui.painter().text(
                        amt_pos,
                        egui::Align2::LEFT_CENTER,
                        format_comma_amount(PRIZE_LADDER[idx]),
                        egui::FontId::proportional(16.0),
                        amt_color,
                    );
                }
            });
    }

    fn render_top_emblems_bar(&mut self, ui: &mut egui::Ui) {
        let can_act = matches!(self.state.phase, AnswerPhase::Waiting);
        let avail_w = ui.available_width();
        let bar_h = 102.0;

        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, bar_h), Sense::hover());
        let cy = bar_rect.center().y;

        // 1. Left: Classic Millionaire round logo
        let logo_center = Pos2::new(bar_rect.min.x + 54.0, cy);
        paint_millionaire_logo(ui.painter(), logo_center, 48.0);

        // 2. Three iconic circular lifeline badges (50/50, Phone, Audience)
        let r = 35.0;
        let gap = ((avail_w - 280.0) / 3.2).clamp(90.0, 145.0);
        let start_x = bar_rect.min.x + 175.0;

        // 50/50 circle
        let c1 = Pos2::new(start_x, cy);
        if self.circular_lifeline(ui, "top_5050", c1, r, !self.state.lifelines.fifty_fifty_used, can_act, LifelineIcon::FiftyFifty) {
            self.state.use_fifty_fifty();
        }

        // Phone a Friend circle
        let c2 = Pos2::new(start_x + gap, cy);
        if self.circular_lifeline(ui, "top_phone", c2, r, !self.state.lifelines.phone_used, can_act, LifelineIcon::Phone) {
            self.state.use_phone_friend();
        }

        // Ask the Audience circle
        let c3 = Pos2::new(start_x + gap * 2.0, cy);
        if self.circular_lifeline(ui, "top_audience", c3, r, !self.state.lifelines.audience_used, can_act, LifelineIcon::Audience) {
            self.state.use_audience_poll();
        }

        // Right side of top bar: Banknote / Walk-away quick icon
        let walk_amount = self.state.current_secured_walkaway();
        let bank_center = Pos2::new(bar_rect.max.x - 52.0, cy);
        let bank_rect = Rect::from_center_size(bank_center, Vec2::splat(64.0));
        let bank_resp = ui.interact(bank_rect, ui.make_persistent_id("top_banknote"), Sense::click());
        paint_banknote_icon(ui.painter(), bank_center, walk_amount > 0 && can_act, bank_resp.hovered());
        if walk_amount > 0 && can_act && bank_resp.clicked() {
            self.state.walk_away();
        }
    }

    fn circular_lifeline(
        &self,
        ui: &mut egui::Ui,
        id_salt: &str,
        center: Pos2,
        radius: f32,
        available: bool,
        can_act: bool,
        icon: LifelineIcon,
    ) -> bool {
        let hit_rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
        let resp = ui.interact(hit_rect, ui.make_persistent_id(id_salt), Sense::click());
        let enabled = available && can_act;
        let hovered = enabled && resp.hovered();

        let p = ui.painter();
        // Outer metallic ring
        let ring_col = if hovered {
            GOLD
        } else if available {
            SILVER_BORDER
        } else {
            SILVER_DIM
        };
        let fill_col = if hovered {
            Color32::from_rgb(56, 86, 128)
        } else if available {
            Color32::from_rgb(42, 66, 98)
        } else {
            Color32::from_rgb(20, 34, 56)
        };
        let inner_col = if available {
            Color32::from_rgb(84, 108, 138)
        } else {
            Color32::from_rgb(32, 46, 68)
        };

        p.circle_filled(center, radius, fill_col);
        p.circle_filled(center, radius - 5.0, inner_col);
        p.circle_stroke(center, radius, Stroke::new(2.5, ring_col));

        let fg = if available { BOX_BLACK } else { Color32::from_rgb(70, 82, 102) };
        match icon {
            LifelineIcon::FiftyFifty => {
                p.text(
                    Pos2::new(center.x - 10.0, center.y - 8.0),
                    egui::Align2::CENTER_CENTER,
                    "50",
                    egui::FontId::proportional(15.0),
                    fg,
                );
                p.line_segment(
                    [Pos2::new(center.x - 12.0, center.y + 12.0), Pos2::new(center.x + 12.0, center.y - 12.0)],
                    Stroke::new(2.2, fg),
                );
                p.text(
                    Pos2::new(center.x + 10.0, center.y + 10.0),
                    egui::Align2::CENTER_CENTER,
                    "50",
                    egui::FontId::proportional(15.0),
                    fg,
                );
            }
            LifelineIcon::Phone => {
                // Stylized mobile phone silhouette
                let body = Rect::from_center_size(Pos2::new(center.x, center.y + 3.0), Vec2::new(16.0, 28.0));
                p.rect_filled(body, CornerRadius::same(3), fg);
                // Antenna
                p.line_segment(
                    [Pos2::new(center.x + 4.0, body.min.y), Pos2::new(center.x + 6.0, body.min.y - 9.0)],
                    Stroke::new(2.5, fg),
                );
                // Screen
                let scr = Rect::from_min_size(Pos2::new(body.min.x + 3.0, body.min.y + 4.0), Vec2::new(10.0, 9.0));
                p.rect_filled(scr, CornerRadius::same(1), inner_col);
            }
            LifelineIcon::Audience => {
                // Three stylized audience silhouettes
                for (dx, dy, scale) in [(-12.0, 2.0, 0.85), (12.0, 2.0, 0.85), (0.0, -2.0, 1.0)] {
                    let hc = Pos2::new(center.x + dx, center.y + dy - 7.0 * scale);
                    p.circle_filled(hc, 4.5 * scale, fg);
                    let sh = Rect::from_center_size(
                        Pos2::new(center.x + dx, center.y + dy + 6.0 * scale),
                        Vec2::new(11.0 * scale, 13.0 * scale),
                    );
                    p.rect_filled(sh, CornerRadius::same(4), fg);
                }
            }
        }

        // Classic red X over used lifeline
        if !available {
            let d = radius * 0.68;
            p.line_segment(
                [Pos2::new(center.x - d, center.y - d), Pos2::new(center.x + d, center.y + d)],
                Stroke::new(3.5, WRONG_RED),
            );
            p.line_segment(
                [Pos2::new(center.x + d, center.y - d), Pos2::new(center.x - d, center.y + d)],
                Stroke::new(3.5, WRONG_RED),
            );
        }

        enabled && resp.clicked()
    }

    fn render_question_and_answers(&mut self, ui: &mut egui::Ui) {
        let Some(q) = self.state.current_question().cloned() else {
            return;
        };

        let avail_w = ui.available_width();

        // 1. Main Question Box (Pure black, crisp silver border, centered bold white text)
        Frame::new()
            .fill(BOX_BLACK)
            .stroke(Stroke::new(1.5, SILVER_BORDER))
            .corner_radius(CornerRadius::same(2))
            .inner_margin(Margin::symmetric(24, 22))
            .show(ui, |ui| {
                ui.set_width((avail_w - 50.0).max(200.0));
                ui.set_min_height(104.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&q.question)
                            .size(20.5)
                            .strong()
                            .color(TEXT_WHITE),
                    );
                    ui.add_space(8.0);
                    let diff_label = match q.difficulty {
                        1 => "Лёгкий",
                        2 => "Средний",
                        _ => "Сложный",
                    };
                    ui.label(
                        RichText::new(format!("Тема: {}  ·  Уровень: {}", q.topic, diff_label))
                            .size(12.5)
                            .color(TEXT_MUTED),
                    );
                });
            });

        ui.add_space(12.0);

        // 2. Classic Current Winnings Strip ("• 0 •" / "• 5 000 •")
        let secured = self.state.current_secured_walkaway();
        let strip_text = match self.state.phase {
            AnswerPhase::Locked { chosen, .. } => {
                format!("•  Ответ {} принят... Проверяем!  •", OPTION_LABELS[chosen])
            }
            AnswerPhase::Revealed { is_correct: true, .. } => {
                format!("•  Верно! Выигрыш: {}  •", format_rubles(PRIZE_LADDER[self.state.current_index]))
            }
            AnswerPhase::Revealed { is_correct: false, .. } => {
                format!("•  Неверно! Несгораемая сумма: {}  •", format_rubles(self.state.guaranteed_prize()))
            }
            AnswerPhase::Waiting => {
                format!("•  {}  •", format_comma_amount(secured))
            }
        };
        let strip_color = match self.state.phase {
            AnswerPhase::Revealed { is_correct: true, .. } => CORRECT_GREEN,
            AnswerPhase::Revealed { is_correct: false, .. } => WRONG_RED,
            _ => GOLD,
        };

        Frame::new()
            .fill(BOX_BLACK)
            .stroke(Stroke::new(1.5, SILVER_BORDER))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.set_width((avail_w - 34.0).max(200.0));
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(strip_text).size(19.0).strong().color(strip_color));
                });
            });

        // Optional lifeline result panel (Audience poll / Friend hint)
        if self.state.audience_poll.is_some() || self.state.friend_hint.is_some() {
            ui.add_space(10.0);
            ui.horizontal_top(|ui| {
                if let Some(votes) = self.state.audience_poll {
                    self.render_audience_card(ui, votes);
                }
                if let Some(hint) = &self.state.friend_hint {
                    if self.state.audience_poll.is_some() {
                        ui.add_space(10.0);
                    }
                    self.render_friend_card(ui, &hint.friend_name, &hint.message);
                }
            });
        }

        ui.add_space(14.0);

        // 3. 2x2 Answer Grid — allocated row-by-row with exact non-overlapping rects!
        let gap = 14.0;
        let btn_w = ((avail_w - gap) / 2.0).max(160.0);
        let btn_h = 68.0;

        for row in 0..2 {
            let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, btn_h), Sense::hover());
            let left_rect = Rect::from_min_size(row_rect.min, Vec2::new(btn_w, btn_h));
            let right_rect = Rect::from_min_size(
                Pos2::new(row_rect.min.x + btn_w + gap, row_rect.min.y),
                Vec2::new(btn_w, btn_h),
            );

            let left_idx = row * 2;
            let right_idx = row * 2 + 1;
            self.render_answer_button_at(ui, left_idx, &q.options[left_idx], q.correct, left_rect);
            self.render_answer_button_at(ui, right_idx, &q.options[right_idx], q.correct, right_rect);

            if row == 0 {
                ui.add_space(12.0);
            }
        }

        // 4. Explanation & Continue bar after reveal
        if let AnswerPhase::Revealed { is_correct, .. } = self.state.phase {
            ui.add_space(12.0);
            let border_col = if is_correct { CORRECT_GREEN } else { WRONG_RED };
            let next_label = if !is_correct {
                "К результатам →"
            } else if self.state.current_index + 1 >= self.state.questions.len() {
                "Забрать 3 000 000 ₽! →"
            } else {
                "Следующий вопрос →"
            };

            Frame::new()
                .fill(BOX_BLACK)
                .stroke(Stroke::new(1.8, border_col))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width((avail_w - 30.0).max(200.0));
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width((avail_w - 240.0).max(160.0));
                            ui.label(
                                RichText::new(&q.explanation)
                                    .size(13.5)
                                    .color(TEXT_WHITE),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let next_btn = egui::Button::new(
                                RichText::new(next_label)
                                    .size(15.0)
                                    .strong()
                                    .color(BOX_BLACK),
                            )
                            .fill(GOLD_BAR)
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(190.0, 38.0));
                            if ui.add(next_btn).clicked() {
                                self.state.proceed_after_reveal();
                            }
                        });
                    });
                });
        }

        ui.add_space(14.0);

        // 5. Classic Bottom Action Bar ([50/50] [Звонок другу] [Помощь зала] ... [Беру деньги!])
        self.render_bottom_action_bar(ui);
    }

    fn render_answer_button_at(
        &mut self,
        ui: &mut egui::Ui,
        idx: usize,
        text: &str,
        correct_idx: usize,
        rect: Rect,
    ) {
        let is_eliminated = self.state.eliminated[idx];
        let can_click = matches!(self.state.phase, AnswerPhase::Waiting) && !is_eliminated;

        let response = ui.interact(
            rect,
            ui.make_persistent_id(("answer_btn", idx)),
            Sense::click(),
        );
        let hovered = can_click && response.hovered();

        let (fill, stroke_col, label_col, text_col) = if is_eliminated {
            (
                Color32::from_rgb(6, 12, 22),
                SILVER_DIM,
                SILVER_DIM,
                SILVER_DIM,
            )
        } else {
            match self.state.phase {
                AnswerPhase::Waiting => (
                    if hovered { BOX_HOVER } else { BOX_BLACK },
                    if hovered { GOLD } else { SILVER_BORDER },
                    GOLD,
                    TEXT_WHITE,
                ),
                AnswerPhase::Locked { chosen, .. } if chosen == idx => {
                    (LOCKED_ORANGE, TEXT_WHITE, BOX_BLACK, BOX_BLACK)
                }
                AnswerPhase::Locked { .. } => (BOX_BLACK, SILVER_BORDER, GOLD_DIM, TEXT_MUTED),
                AnswerPhase::Revealed { chosen, is_correct } => {
                    if idx == correct_idx {
                        (CORRECT_GREEN, TEXT_WHITE, TEXT_WHITE, TEXT_WHITE)
                    } else if idx == chosen && !is_correct {
                        (WRONG_RED, TEXT_WHITE, TEXT_WHITE, TEXT_WHITE)
                    } else {
                        (BOX_BLACK, SILVER_DIM, GOLD_DIM, TEXT_MUTED)
                    }
                }
            }
        };

        ui.painter().rect(
            rect,
            CornerRadius::same(8),
            fill,
            Stroke::new(1.6, stroke_col),
            StrokeKind::Inside,
        );

        if !is_eliminated {
            let inner = rect.shrink2(Vec2::new(16.0, 6.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.set_clip_rect(inner);
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new(format!("{}:", OPTION_LABELS[idx]))
                            .size(18.0)
                            .strong()
                            .color(label_col),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(RichText::new(text).size(15.5).color(text_col))
                            .wrap()
                            .selectable(false),
                    );
                });
            });
        }

        if can_click && response.clicked() {
            self.state.select_answer(idx);
        }
    }

    fn render_bottom_action_bar(&mut self, ui: &mut egui::Ui) {
        let can_act = matches!(self.state.phase, AnswerPhase::Waiting);

        ui.horizontal(|ui| {
            if classic_black_button(
                ui,
                "50/50",
                88.0,
                !self.state.lifelines.fifty_fifty_used && can_act,
            ) {
                self.state.use_fifty_fifty();
            }
            ui.add_space(8.0);
            if classic_black_button(
                ui,
                "Звонок другу",
                156.0,
                !self.state.lifelines.phone_used && can_act,
            ) {
                self.state.use_phone_friend();
            }
            ui.add_space(8.0);
            if classic_black_button(
                ui,
                "Помощь зала",
                156.0,
                !self.state.lifelines.audience_used && can_act,
            ) {
                self.state.use_audience_poll();
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let walk_enabled = self.state.current_secured_walkaway() > 0 && can_act;
                if classic_black_button(ui, "Беру деньги!", 156.0, walk_enabled) {
                    self.state.walk_away();
                }
            });
        });
    }

    fn render_audience_card(&self, ui: &mut egui::Ui, votes: [u8; 4]) {
        Frame::new()
            .fill(BOX_BLACK)
            .stroke(Stroke::new(1.3, SILVER_BORDER))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(230.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Помощь зала").size(13.5).strong().color(GOLD));
                    ui.add_space(4.0);
                    for i in 0..4 {
                        let pct = votes[i];
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}:", OPTION_LABELS[i]))
                                    .size(13.0)
                                    .strong()
                                    .color(GOLD),
                            );
                            let bar_max = 125.0;
                            let bar_w = (bar_max * (pct as f32 / 100.0)).max(2.0);
                            let (bar_rect, _) =
                                ui.allocate_exact_size(Vec2::new(bar_max, 11.0), Sense::hover());
                            ui.painter().rect_filled(
                                bar_rect,
                                CornerRadius::same(3),
                                STUDIO_BLUE_DARK,
                            );
                            let filled = Rect::from_min_size(
                                bar_rect.min,
                                Vec2::new(bar_w, bar_rect.height()),
                            );
                            ui.painter().rect_filled(filled, CornerRadius::same(3), GOLD_BAR);
                            ui.label(
                                RichText::new(format!("{:>3}%", pct))
                                    .size(12.5)
                                    .color(TEXT_WHITE),
                            );
                        });
                    }
                });
            });
    }

    fn render_friend_card(&self, ui: &mut egui::Ui, friend_name: &str, message: &str) {
        Frame::new()
            .fill(BOX_BLACK)
            .stroke(Stroke::new(1.3, SILVER_BORDER))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(250.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("Звонок другу · {friend_name}"))
                            .size(13.5)
                            .strong()
                            .color(GOLD),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(RichText::new(message).size(13.5).color(TEXT_WHITE))
                            .wrap(),
                    );
                });
            });
    }

    fn render_game_over_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(STUDIO_BLUE).inner_margin(Margin::same(28)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);

                    let (headline, sub, accent) = match self.state.outcome {
                        Some(Outcome::WonGrandPrize) => (
                            "ПОЗДРАВЛЯЕМ! ВЫ МИЛЛИОНЕР!",
                            "Вы безошибочно ответили на все 15 вопросов по программированию!",
                            GOLD,
                        ),
                        Some(Outcome::WalkedAway) => (
                            "ВЫ ЗАБРАЛИ ВЫИГРЫШ!",
                            "Мудрое решение — деньги в кармане.",
                            CORRECT_GREEN,
                        ),
                        _ => (
                            "ИГРА ОКОНЧЕНА",
                            "Не переживайте — каждая ошибка делает код и знания сильнее!",
                            Color32::from_rgb(255, 118, 122),
                        ),
                    };

                    ui.label(RichText::new(headline).size(34.0).strong().color(accent));
                    ui.add_space(8.0);
                    ui.label(RichText::new(sub).size(17.0).color(TEXT_WHITE));

                    ui.add_space(26.0);

                    Frame::new()
                        .fill(BOX_BLACK)
                        .stroke(Stroke::new(2.0, SILVER_BORDER))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(44, 26))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("ВАШ ВЫИГРЫШ")
                                        .size(15.0)
                                        .strong()
                                        .color(TEXT_MUTED),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format_rubles(self.state.final_prize))
                                        .size(44.0)
                                        .strong()
                                        .color(GOLD),
                                );
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Верных ответов: {} из 15   |   Лучший результат: {}",
                                        self.state.answered_correctly_in_run,
                                        format_rubles(self.state.best_prize)
                                    ))
                                    .size(15.0)
                                    .color(TEXT_WHITE),
                                );
                            });
                        });

                    ui.add_space(28.0);

                    ui.horizontal(|ui| {
                        ui.add_space((ui.available_width() - 440.0).max(0.0) / 2.0);

                        let again_btn = egui::Button::new(
                            RichText::new("СЫГРАТЬ ЕЩЁ РАЗ")
                                .size(17.0)
                                .strong()
                                .color(BOX_BLACK),
                        )
                        .fill(GOLD_BAR)
                        .stroke(Stroke::new(1.5, TEXT_WHITE))
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(210.0, 48.0));

                        if ui.add(again_btn).clicked() {
                            self.state.start_new_game();
                        }

                        ui.add_space(16.0);

                        let menu_btn = egui::Button::new(
                            RichText::new("В ГЛАВНОЕ МЕНЮ")
                                .size(17.0)
                                .strong()
                                .color(GOLD),
                        )
                        .fill(BOX_BLACK)
                        .stroke(Stroke::new(1.5, SILVER_BORDER))
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(210.0, 48.0));

                        if ui.add(menu_btn).clicked() {
                            self.state.screen = Screen::Start;
                        }
                    });
                });
            });
    }
}

impl eframe::App for MillionaireApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.state.tick() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        self.handle_keyboard(ctx);

        match self.state.screen {
            Screen::Start => self.render_start_screen(ctx),
            Screen::Playing => self.render_playing_screen(ctx),
            Screen::GameOver => self.render_game_over_screen(ctx),
        }
    }
}

#[derive(Clone, Copy)]
enum LifelineIcon {
    FiftyFifty,
    Phone,
    Audience,
}

fn classic_black_button(ui: &mut egui::Ui, label: &str, width: f32, enabled: bool) -> bool {
    let text_col = if enabled { GOLD } else { SILVER_DIM };
    let border_col = if enabled { SILVER_BORDER } else { SILVER_DIM };
    let btn = egui::Button::new(RichText::new(label).size(15.5).strong().color(text_col))
        .fill(BOX_BLACK)
        .stroke(Stroke::new(1.5, border_col))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(width, 40.0));
    ui.add_enabled(enabled, btn).clicked()
}

fn format_comma_amount(amount: u32) -> String {
    let s = amount.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

/// Paints a stylized classic circular "Who Wants to Be a Millionaire" emblem.
fn paint_millionaire_logo(p: &egui::Painter, center: Pos2, radius: f32) {
    // Outer purple/blue ring
    p.circle_filled(center, radius, Color32::from_rgb(38, 22, 82));
    p.circle_stroke(center, radius, Stroke::new(2.5, SILVER_BORDER));
    p.circle_filled(center, radius * 0.80, Color32::from_rgb(18, 12, 48));
    p.circle_stroke(center, radius * 0.80, Stroke::new(1.6, GOLD));

    // Radial neon-green / violet rays inside the emblem
    let rays = 12;
    for i in 0..rays {
        let angle = (i as f32 / rays as f32) * TAU;
        let col = if i % 2 == 0 {
            Color32::from_rgb(66, 200, 112)
        } else {
            Color32::from_rgb(138, 86, 214)
        };
        let p1 = Pos2::new(
            center.x + angle.cos() * radius * 0.18,
            center.y + angle.sin() * radius * 0.18,
        );
        let p2 = Pos2::new(
            center.x + angle.cos() * radius * 0.76,
            center.y + angle.sin() * radius * 0.76,
        );
        p.line_segment([p1, p2], Stroke::new(2.0, col));
    }

    // Center dark ribbon band
    let band = Rect::from_center_size(center, Vec2::new(radius * 1.92, radius * 0.42));
    p.rect_filled(band, CornerRadius::same(4), Color32::from_rgb(14, 24, 58));
    p.rect_stroke(band, CornerRadius::same(4), Stroke::new(1.5, GOLD), StrokeKind::Inside);

    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        "МИЛЛИОНЕРОМ",
        egui::FontId::proportional((radius * 0.24).max(10.0)),
        TEXT_WHITE,
    );
    p.text(
        Pos2::new(center.x, center.y - radius * 0.89),
        egui::Align2::CENTER_CENTER,
        "КТО ХОЧЕТ СТАТЬ",
        egui::FontId::proportional((radius * 0.15).max(8.0)),
        GOLD,
    );
    p.text(
        Pos2::new(center.x, center.y + radius * 0.89),
        egui::Align2::CENTER_CENTER,
        "КОД · 400",
        egui::FontId::proportional((radius * 0.15).max(8.0)),
        GOLD,
    );
}

fn paint_banknote_icon(p: &egui::Painter, center: Pos2, enabled: bool, hovered: bool) {
    let col = if hovered {
        Color32::from_rgb(112, 224, 134)
    } else if enabled {
        Color32::from_rgb(76, 186, 102)
    } else {
        Color32::from_rgb(48, 82, 70)
    };
    let rect = Rect::from_center_size(center, Vec2::new(34.0, 44.0));
    p.rect_filled(rect, CornerRadius::same(5), col);
    p.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(2.0, if hovered { GOLD } else { TEXT_WHITE }),
        StrokeKind::Inside,
    );
    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        "₽",
        egui::FontId::proportional(22.0),
        BOX_BLACK,
    );
}

fn paint_studio_host_badge(p: &egui::Painter, rect: Rect, question_num: usize, guaranteed: u32) {
    p.rect_filled(rect, CornerRadius::same(4), STUDIO_BLUE_DARK);
    p.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.5, SILVER_BORDER), StrokeKind::Inside);

    // Subtle studio spotlight circles
    let c = Pos2::new(rect.center().x, rect.min.y + 34.0);
    p.circle_filled(c, 22.0, Color32::from_rgb(18, 56, 108));
    p.circle_stroke(c, 22.0, Stroke::new(1.8, GOLD));
    p.text(
        c,
        egui::Align2::CENTER_CENTER,
        format!("{}/15", question_num),
        egui::FontId::proportional(14.0),
        GOLD,
    );

    p.text(
        Pos2::new(rect.center().x, rect.max.y - 26.0),
        egui::Align2::CENTER_CENTER,
        "ПРОГРАММИРОВАНИЕ",
        egui::FontId::proportional(12.0),
        TEXT_WHITE,
    );
    p.text(
        Pos2::new(rect.center().x, rect.max.y - 10.0),
        egui::Align2::CENTER_CENTER,
        format!("Несгораемая: {}", format_rubles(guaranteed)),
        egui::FontId::proportional(11.5),
        GOLD,
    );
}

fn configure_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = STUDIO_BLUE;
    visuals.panel_fill = STUDIO_BLUE;
    visuals.override_text_color = Some(TEXT_WHITE);
    ctx.set_visuals(visuals);
}

fn configure_fonts(ctx: &egui::Context) {
    let candidates = [
        r"C:\Windows\Fonts\segoeui.ttf",
        r"C:\Windows\Fonts\arial.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("win_ui".to_owned(), FontData::from_owned(bytes).into());
            if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
                prop.insert(0, "win_ui".to_owned());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}
