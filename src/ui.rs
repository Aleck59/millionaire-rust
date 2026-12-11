use crate::game::{
    format_rubles, AnswerPhase, GameState, Outcome, Screen, OPTION_LABELS, PRIZE_LADDER,
    SAFE_HAVENS,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Key, Layout,
    Margin, RichText, Stroke, Vec2,
};
use std::time::Duration;

// TV-show Midnight Blue & Gold color palette
const BG_DARK: Color32 = Color32::from_rgb(7, 13, 34);
const PANEL_BG: Color32 = Color32::from_rgb(13, 24, 58);
const CARD_BG: Color32 = Color32::from_rgb(18, 34, 80);
const CARD_HOVER: Color32 = Color32::from_rgb(28, 52, 118);
const GOLD: Color32 = Color32::from_rgb(245, 197, 66);
const GOLD_DIM: Color32 = Color32::from_rgb(184, 144, 48);
const BORDER_BLUE: Color32 = Color32::from_rgb(66, 116, 214);
const TEXT_LIGHT: Color32 = Color32::from_rgb(240, 244, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(154, 173, 212);
const LOCKED_ORANGE: Color32 = Color32::from_rgb(230, 140, 28);
const CORRECT_GREEN: Color32 = Color32::from_rgb(34, 168, 92);
const WRONG_RED: Color32 = Color32::from_rgb(206, 52, 58);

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
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin::same(28)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);

                    // Golden emblem badge
                    Frame::new()
                        .fill(PANEL_BG)
                        .stroke(Stroke::new(3.0, GOLD))
                        .corner_radius(CornerRadius::same(48))
                        .inner_margin(Margin::symmetric(28, 18))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("₽  1 000 000+")
                                    .size(22.0)
                                    .strong()
                                    .color(GOLD),
                            );
                        });

                    ui.add_space(22.0);
                    ui.label(
                        RichText::new("КТО ХОЧЕТ СТАТЬ МИЛЛИОНЕРОМ?")
                            .size(34.0)
                            .strong()
                            .color(TEXT_LIGHT),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Базовое программирование · База из 100 вопросов")
                            .size(18.0)
                            .color(GOLD),
                    );

                    ui.add_space(28.0);

                    // Rules card
                    Frame::new()
                        .fill(PANEL_BG)
                        .stroke(Stroke::new(1.5, BORDER_BLUE))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::same(22))
                        .show(ui, |ui| {
                            ui.set_max_width(680.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("Правила игры")
                                        .size(19.0)
                                        .strong()
                                        .color(GOLD),
                                );
                                ui.add_space(8.0);
                                let rules = [
                                    "• 15 вопросов возрастающей сложности из базы 100 вопросов (5 лёгких, 5 средних, 5 сложных).",
                                    "• Главный приз — 3 000 000 ₽. Несгораемые суммы: 5 000 ₽ (вопрос 5) и 100 000 ₽ (вопрос 10).",
                                    "• Доступны 3 классические подсказки: «50:50», «Помощь зала» и «Звонок другу».",
                                    "• После любого верного ответа можно забрать текущий выигрыш или рискнуть дальше.",
                                    "• Управление: клик мышью или клавиши 1–4 (A–D), Enter/Пробел — следующий вопрос.",
                                ];
                                for r in rules {
                                    ui.label(RichText::new(r).size(15.0).color(TEXT_LIGHT));
                                    ui.add_space(4.0);
                                }
                            });
                        });

                    ui.add_space(26.0);

                    let start_btn = egui::Button::new(
                        RichText::new("НАЧАТЬ ИГРУ")
                            .size(22.0)
                            .strong()
                            .color(BG_DARK),
                    )
                    .fill(GOLD)
                    .stroke(Stroke::new(2.0, Color32::WHITE))
                    .corner_radius(CornerRadius::same(12))
                    .min_size(Vec2::new(280.0, 56.0));

                    if ui.add(start_btn).clicked() {
                        self.state.start_new_game();
                    }

                    if self.state.games_played > 0 {
                        ui.add_space(18.0);
                        ui.label(
                            RichText::new(format!(
                                "Сыграно игр: {}   |   Лучший выигрыш: {}",
                                self.state.games_played,
                                format_rubles(self.state.best_prize)
                            ))
                            .size(15.0)
                            .color(TEXT_MUTED),
                        );
                    }
                });
            });
    }

    fn render_playing_screen(&mut self, ctx: &egui::Context) {
        // Right sidebar: Prize Ladder
        egui::SidePanel::right("prize_ladder_panel")
            .resizable(false)
            .exact_width(250.0)
            .frame(
                Frame::new()
                    .fill(PANEL_BG)
                    .stroke(Stroke::new(1.0, BORDER_BLUE))
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                self.render_prize_ladder(ui);
            });

        // Main playing area
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin::same(22)))
            .show(ctx, |ui| {
                self.render_top_bar(ui);
                ui.add_space(14.0);
                self.render_question_and_answers(ui);
            });
    }

    fn render_prize_ladder(&self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("ДЕНЕЖНАЯ ЛЕСТНИЦА")
                    .size(14.0)
                    .strong()
                    .color(GOLD),
            );
        });
        ui.add_space(10.0);

        for idx in (0..PRIZE_LADDER.len()).rev() {
            let is_current = idx == self.state.current_index;
            let is_passed = idx < self.state.answered_correctly_in_run;
            let is_safe = SAFE_HAVENS.contains(&idx) || idx == PRIZE_LADDER.len() - 1;

            let bg = if is_current {
                LOCKED_ORANGE
            } else if is_passed {
                Color32::from_rgb(20, 62, 54)
            } else {
                Color32::TRANSPARENT
            };

            let num_color = if is_current {
                BG_DARK
            } else if is_safe {
                GOLD
            } else if is_passed {
                CORRECT_GREEN
            } else {
                TEXT_MUTED
            };

            let amt_color = if is_current {
                BG_DARK
            } else if is_safe {
                GOLD
            } else if is_passed {
                TEXT_LIGHT
            } else {
                TEXT_LIGHT
            };

            Frame::new()
                .fill(bg)
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let num_str = format!("{:>2}", idx + 1);
                        ui.label(RichText::new(num_str).size(14.0).strong().color(num_color));
                        if is_safe {
                            ui.label(RichText::new("★").size(13.0).color(num_color));
                        } else {
                            ui.label(RichText::new("·").size(13.0).color(num_color));
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format_rubles(PRIZE_LADDER[idx]))
                                    .size(14.5)
                                    .strong()
                                    .color(amt_color),
                            );
                        });
                    });
                });
            ui.add_space(2.0);
        }

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        ui.label(
            RichText::new(format!(
                "Несгораемая: {}",
                format_rubles(self.state.guaranteed_prize())
            ))
            .size(13.5)
            .color(GOLD_DIM),
        );
    }

    fn render_top_bar(&mut self, ui: &mut egui::Ui) {
        let can_act = matches!(self.state.phase, AnswerPhase::Waiting);

        ui.horizontal(|ui| {
            // Lifelines
            self.lifeline_button(ui, "50 : 50", !self.state.lifelines.fifty_fifty_used && can_act, |s| {
                s.use_fifty_fifty();
            });
            ui.add_space(6.0);
            self.lifeline_button(ui, "Помощь зала", !self.state.lifelines.audience_used && can_act, |s| {
                s.use_audience_poll();
            });
            ui.add_space(6.0);
            self.lifeline_button(ui, "Звонок другу", !self.state.lifelines.phone_used && can_act, |s| {
                s.use_phone_friend();
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let walk_amount = self.state.current_secured_walkaway();
                let walk_enabled = walk_amount > 0 && can_act;
                let walk_label = if walk_amount > 0 {
                    format!("Забрать {}", format_rubles(walk_amount))
                } else {
                    "Забрать деньги".to_string()
                };

                let btn = egui::Button::new(
                    RichText::new(walk_label)
                        .size(14.0)
                        .strong()
                        .color(if walk_enabled { BG_DARK } else { TEXT_MUTED }),
                )
                .fill(if walk_enabled { GOLD } else { PANEL_BG })
                .stroke(Stroke::new(1.5, if walk_enabled { GOLD } else { BORDER_BLUE }))
                .corner_radius(CornerRadius::same(10))
                .min_size(Vec2::new(155.0, 38.0));

                if ui.add_enabled(walk_enabled, btn).clicked() {
                    self.state.walk_away();
                }
            });
        });
    }

    fn lifeline_button(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        enabled: bool,
        on_click: impl FnOnce(&mut GameState),
    ) {
        let fill = if enabled { CARD_BG } else { Color32::from_rgb(16, 22, 40) };
        let stroke_color = if enabled { GOLD } else { Color32::from_rgb(56, 66, 92) };
        let text_color = if enabled { GOLD } else { Color32::from_rgb(90, 102, 130) };

        let btn = egui::Button::new(RichText::new(label).size(14.5).strong().color(text_color))
            .fill(fill)
            .stroke(Stroke::new(1.8, stroke_color))
            .corner_radius(CornerRadius::same(20))
            .min_size(Vec2::new(112.0, 38.0));

        if ui.add_enabled(enabled, btn).clicked() {
            on_click(&mut self.state);
        }
    }

    fn render_question_and_answers(&mut self, ui: &mut egui::Ui) {
        let Some(q) = self.state.current_question().cloned() else {
            return;
        };

        let diff_label = match q.difficulty {
            1 => "Лёгкий",
            2 => "Средний",
            _ => "Сложный",
        };
        let target_prize = PRIZE_LADDER[self.state.current_index];

        // Question metadata row
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "ВОПРОС {} ИЗ 15  ·  НА КОНУ {}",
                    self.state.current_index + 1,
                    format_rubles(target_prize)
                ))
                .size(14.5)
                .strong()
                .color(GOLD),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Тема: {}  |  Уровень: {}", q.topic, diff_label))
                        .size(13.5)
                        .color(TEXT_MUTED),
                );
            });
        });

        ui.add_space(10.0);

        // Question box
        Frame::new()
            .fill(PANEL_BG)
            .stroke(Stroke::new(2.0, BORDER_BLUE))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::symmetric(24, 24))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(96.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(&q.question)
                            .size(21.0)
                            .strong()
                            .color(TEXT_LIGHT),
                    );
                });
            });

        // Optional lifeline output panels (Audience poll / Friend hint)
        if self.state.audience_poll.is_some() || self.state.friend_hint.is_some() {
            ui.add_space(12.0);
            ui.horizontal_top(|ui| {
                if let Some(votes) = self.state.audience_poll {
                    self.render_audience_card(ui, votes);
                }
                if let Some(hint) = &self.state.friend_hint {
                    if self.state.audience_poll.is_some() {
                        ui.add_space(10.0);
                    }
                    self.render_friend_card(ui, hint.friend_name.as_str(), hint.message.as_str());
                }
            });
        }

        ui.add_space(16.0);

        // 2x2 grid of answer buttons
        let avail_w = ui.available_width();
        let gap = 12.0;
        let btn_w = ((avail_w - gap) / 2.0).max(180.0);
        let btn_h = 74.0;

        for row in 0..2 {
            ui.horizontal(|ui| {
                for col in 0..2 {
                    let idx = row * 2 + col;
                    if col > 0 {
                        ui.add_space(gap);
                    }
                    self.render_answer_button(ui, idx, &q.options[idx], q.correct, Vec2::new(btn_w, btn_h));
                }
            });
            if row == 0 {
                ui.add_space(gap);
            }
        }

        ui.add_space(16.0);

        // Status / Reveal / Explanation bar
        match self.state.phase {
            AnswerPhase::Waiting => {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("Выберите вариант ответа (мышью или клавишами 1–4 / A–D)")
                            .size(13.5)
                            .color(TEXT_MUTED),
                    );
                });
            }
            AnswerPhase::Locked { chosen, .. } => {
                Frame::new()
                    .fill(Color32::from_rgb(48, 34, 12))
                    .stroke(Stroke::new(1.5, LOCKED_ORANGE))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Ответ {} принят... Проверяем!",
                                    OPTION_LABELS[chosen]
                                ))
                                .size(16.0)
                                .strong()
                                .color(GOLD),
                            );
                        });
                    });
            }
            AnswerPhase::Revealed { is_correct, .. } => {
                let (border_col, title, title_col, btn_text) = if is_correct {
                    let next_label = if self.state.current_index + 1 >= self.state.questions.len() {
                        "Забрать главный приз! →"
                    } else {
                        "Следующий вопрос →"
                    };
                    (CORRECT_GREEN, "Верно!", CORRECT_GREEN, next_label)
                } else {
                    (
                        WRONG_RED,
                        "Неверный ответ",
                        Color32::from_rgb(255, 110, 115),
                        "К результатам →",
                    )
                };

                Frame::new()
                    .fill(PANEL_BG)
                    .stroke(Stroke::new(1.8, border_col))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width((ui.available_width() - 210.0).max(200.0));
                                ui.label(RichText::new(title).size(17.0).strong().color(title_col));
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(&q.explanation)
                                        .size(14.0)
                                        .color(TEXT_LIGHT),
                                );
                            });

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let next_btn = egui::Button::new(
                                    RichText::new(btn_text)
                                        .size(15.0)
                                        .strong()
                                        .color(BG_DARK),
                                )
                                .fill(GOLD)
                                .corner_radius(CornerRadius::same(10))
                                .min_size(Vec2::new(190.0, 44.0));

                                if ui.add(next_btn).clicked() {
                                    self.state.proceed_after_reveal();
                                }
                            });
                        });
                    });
            }
        }
    }

    fn render_answer_button(
        &mut self,
        ui: &mut egui::Ui,
        idx: usize,
        text: &str,
        correct_idx: usize,
        size: Vec2,
    ) {
        let is_eliminated = self.state.eliminated[idx];
        let can_click = matches!(self.state.phase, AnswerPhase::Waiting) && !is_eliminated;

        let (fill, stroke_col, label_col, text_col) = if is_eliminated {
            (
                Color32::from_rgb(11, 17, 36),
                Color32::from_rgb(34, 44, 72),
                Color32::from_rgb(56, 66, 94),
                Color32::from_rgb(56, 66, 94),
            )
        } else {
            match self.state.phase {
                AnswerPhase::Waiting => (CARD_BG, BORDER_BLUE, GOLD, TEXT_LIGHT),
                AnswerPhase::Locked { chosen, .. } if chosen == idx => {
                    (LOCKED_ORANGE, Color32::WHITE, BG_DARK, BG_DARK)
                }
                AnswerPhase::Locked { .. } => (CARD_BG, BORDER_BLUE, GOLD_DIM, TEXT_MUTED),
                AnswerPhase::Revealed { chosen, is_correct } => {
                    if idx == correct_idx {
                        (CORRECT_GREEN, Color32::WHITE, Color32::WHITE, Color32::WHITE)
                    } else if idx == chosen && !is_correct {
                        (WRONG_RED, Color32::WHITE, Color32::WHITE, Color32::WHITE)
                    } else {
                        (Color32::from_rgb(13, 22, 50), Color32::from_rgb(44, 62, 108), GOLD_DIM, TEXT_MUTED)
                    }
                }
            }
        };

        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let hovered = can_click && response.hovered();
        let actual_fill = if hovered { CARD_HOVER } else { fill };
        let actual_stroke = if hovered { GOLD } else { stroke_col };

        ui.painter().rect(
            rect,
            CornerRadius::same(12),
            actual_fill,
            Stroke::new(2.0, actual_stroke),
            egui::StrokeKind::Inside,
        );

        if !is_eliminated {
            let inner = rect.shrink2(Vec2::new(14.0, 8.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(
                        RichText::new(format!("{}:", OPTION_LABELS[idx]))
                            .size(18.0)
                            .strong()
                            .color(label_col),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(RichText::new(text).size(15.0).color(text_col))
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

    fn render_audience_card(&self, ui: &mut egui::Ui, votes: [u8; 4]) {
        Frame::new()
            .fill(PANEL_BG)
            .stroke(Stroke::new(1.2, GOLD_DIM))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(240.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Помощь зала").size(13.5).strong().color(GOLD));
                    ui.add_space(6.0);
                    for i in 0..4 {
                        let pct = votes[i];
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}:", OPTION_LABELS[i]))
                                    .size(13.0)
                                    .strong()
                                    .color(GOLD),
                            );
                            let bar_max = 135.0;
                            let bar_w = (bar_max * (pct as f32 / 100.0)).max(2.0);
                            let (bar_rect, _) =
                                ui.allocate_exact_size(Vec2::new(bar_max, 12.0), egui::Sense::hover());
                            ui.painter().rect_filled(
                                bar_rect,
                                CornerRadius::same(4),
                                Color32::from_rgb(24, 38, 78),
                            );
                            let filled = egui::Rect::from_min_size(
                                bar_rect.min,
                                Vec2::new(bar_w, bar_rect.height()),
                            );
                            ui.painter().rect_filled(filled, CornerRadius::same(4), GOLD);
                            ui.label(
                                RichText::new(format!("{:>3}%", pct))
                                    .size(12.5)
                                    .color(TEXT_LIGHT),
                            );
                        });
                    }
                });
            });
    }

    fn render_friend_card(&self, ui: &mut egui::Ui, friend_name: &str, message: &str) {
        Frame::new()
            .fill(PANEL_BG)
            .stroke(Stroke::new(1.2, GOLD_DIM))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(260.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("Звонок другу · {friend_name}"))
                            .size(13.5)
                            .strong()
                            .color(GOLD),
                    );
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(RichText::new(message).size(13.5).color(TEXT_LIGHT)).wrap(),
                    );
                });
            });
    }

    fn render_game_over_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_DARK).inner_margin(Margin::same(28)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(46.0);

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
                            Color32::from_rgb(255, 115, 120),
                        ),
                    };

                    ui.label(RichText::new(headline).size(34.0).strong().color(accent));
                    ui.add_space(8.0);
                    ui.label(RichText::new(sub).size(17.0).color(TEXT_MUTED));

                    ui.add_space(28.0);

                    Frame::new()
                        .fill(PANEL_BG)
                        .stroke(Stroke::new(2.0, GOLD))
                        .corner_radius(CornerRadius::same(16))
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
                                    .color(TEXT_LIGHT),
                                );
                            });
                        });

                    ui.add_space(30.0);

                    ui.horizontal(|ui| {
                        ui.add_space((ui.available_width() - 440.0).max(0.0) / 2.0);

                        let again_btn = egui::Button::new(
                            RichText::new("СЫГРАТЬ ЕЩЁ РАЗ")
                                .size(17.0)
                                .strong()
                                .color(BG_DARK),
                        )
                        .fill(GOLD)
                        .corner_radius(CornerRadius::same(10))
                        .min_size(Vec2::new(210.0, 48.0));

                        if ui.add(again_btn).clicked() {
                            self.state.start_new_game();
                        }

                        ui.add_space(16.0);

                        let menu_btn = egui::Button::new(
                            RichText::new("В ГЛАВНОЕ МЕНЮ")
                                .size(17.0)
                                .strong()
                                .color(TEXT_LIGHT),
                        )
                        .fill(CARD_BG)
                        .stroke(Stroke::new(1.5, BORDER_BLUE))
                        .corner_radius(CornerRadius::same(10))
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

fn configure_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_DARK;
    visuals.panel_fill = BG_DARK;
    visuals.override_text_color = Some(TEXT_LIGHT);
    ctx.set_visuals(visuals);
}

fn configure_fonts(ctx: &egui::Context) {
    // Load crisp Windows Segoe UI font with full Cyrillic support; fall back to built-in egui fonts.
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
