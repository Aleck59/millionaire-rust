use crate::game::{
    format_rubles, AnswerPhase, GameState, Outcome, Screen, OPTION_LABELS, PRIZE_LADDER,
    SAFE_HAVENS,
};
use crate::themes::{ThemeKind, ThemePalette};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Key,
    Layout, Margin, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Vec2,
};
use std::f32::consts::TAU;
use std::time::Duration;

pub struct MillionaireApp {
    state: GameState,
    applied_theme: Option<ThemeKind>,
}

impl MillionaireApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);
        let state = GameState::new();
        let theme = state.settings.theme;
        apply_theme_visuals(&cc.egui_ctx, theme);
        Self {
            state,
            applied_theme: Some(theme),
        }
    }

    fn palette(&self) -> ThemePalette {
        self.state.settings.theme.palette()
    }

    fn sync_visuals(&mut self, ctx: &egui::Context) {
        if self.applied_theme != Some(self.state.settings.theme) {
            apply_theme_visuals(ctx, self.state.settings.theme);
            self.applied_theme = Some(self.state.settings.theme);
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            if i.key_pressed(Key::M) {
                self.state.toggle_sound();
            }

            if self.state.screen != Screen::Playing {
                return;
            }

            if i.key_pressed(Key::Escape) && !matches!(self.state.phase, AnswerPhase::Locked { .. }) {
                self.state.screen = Screen::Start;
                return;
            }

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
        let pal = self.palette();
        let total_q = self.state.bank.len();

        egui::CentralPanel::default()
            .frame(Frame::new().fill(pal.bg).inner_margin(Margin::same(24)))
            .show(ctx, |ui| {
                // Top settings strip (Theme selector + Sound toggle)
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Тема:").size(13.5).color(pal.text_muted));
                    for theme in ThemeKind::ALL {
                        let active = self.state.settings.theme == theme;
                        let btn = egui::Button::new(
                            RichText::new(theme.label())
                                .size(13.0)
                                .color(if active { pal.text_on_accent } else { pal.text }),
                        )
                        .fill(if active { pal.accent_bar } else { pal.box_fill })
                        .stroke(Stroke::new(1.2, if active { pal.accent } else { pal.border }))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add(btn).clicked() {
                            self.state.set_theme(theme);
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let sound_label = if self.state.sound.enabled {
                            "Звук: Вкл (M)"
                        } else {
                            "Звук: Выкл (M)"
                        };
                        let sbtn = egui::Button::new(
                            RichText::new(sound_label).size(13.0).color(pal.accent),
                        )
                        .fill(pal.box_fill)
                        .stroke(Stroke::new(1.2, pal.border))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add(sbtn).clicked() {
                            self.state.toggle_sound();
                        }
                    });
                });

                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(12.0);
                        let (logo_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(124.0), Sense::hover());
                        paint_millionaire_logo(ui.painter(), logo_rect.center(), 58.0, total_q, &pal);

                        ui.add_space(14.0);
                        ui.label(
                            RichText::new("КТО ХОЧЕТ СТАТЬ МИЛЛИОНЕРОМ?")
                                .size(31.0)
                                .strong()
                                .color(pal.text),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format!(
                                "Вопросы по программированию · в базе {} шт.",
                                total_q
                            ))
                            .size(17.5)
                            .strong()
                            .color(pal.accent),
                        );

                        ui.add_space(18.0);

                        Frame::new()
                            .fill(pal.box_fill)
                            .stroke(Stroke::new(1.5, pal.border))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::same(20))
                            .show(ui, |ui| {
                                ui.set_max_width(680.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Как устроена игра")
                                            .size(17.5)
                                            .strong()
                                            .color(pal.accent),
                                    );
                                    ui.add_space(6.0);
                                    let rules = [
                                        "• В партии 15 вопросов по нарастающей: 5 лёгких, 5 средних и 5 сложных.",
                                        "• Главный приз 3 000 000 ₽. Несгораемые суммы на 5-м (5 000 ₽) и 10-м (100 000 ₽) вопросах.",
                                        "• Есть три подсказки: 50/50, звонок другу и помощь зала. Друг иногда уверенно ошибается.",
                                        "• Деньги можно забрать после любого верного ответа. Клавиши 1–4 (или A–D), Enter и Esc работают с клавиатуры.",
                                    ];
                                    for r in rules {
                                        ui.label(RichText::new(r).size(14.5).color(pal.text));
                                        ui.add_space(3.0);
                                    }
                                });
                            });

                        ui.add_space(20.0);

                        let start_btn = egui::Button::new(
                            RichText::new("НАЧАТЬ ИГРУ")
                                .size(21.0)
                                .strong()
                                .color(pal.text_on_accent),
                        )
                        .fill(pal.accent_bar)
                        .stroke(Stroke::new(2.0, pal.text))
                        .corner_radius(CornerRadius::same(8))
                        .min_size(Vec2::new(270.0, 50.0));

                        if ui.add(start_btn).clicked() {
                            self.state.start_new_game();
                        }

                        ui.add_space(14.0);

                        // External questions.json controls
                        ui.horizontal(|ui| {
                            ui.add_space((ui.available_width() - 360.0).max(0.0) / 2.0);
                            if classic_button(ui, "Открыть questions.json", 180.0, 34.0, true, &pal) {
                                open_questions_file(self.state.bank_path.as_deref());
                            }
                            ui.add_space(8.0);
                            if classic_button(ui, "Обновить базу", 150.0, 34.0, true, &pal) {
                                self.state.reload_questions();
                            }
                        });

                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(&self.state.bank_status)
                                .size(12.0)
                                .color(pal.text_muted),
                        );

                        if self.state.settings.games_played > 0 {
                            ui.add_space(12.0);
                            let acc = if self.state.settings.total_answered > 0 {
                                (self.state.settings.total_correct as f32
                                    / self.state.settings.total_answered as f32
                                    * 100.0)
                                    .round() as u32
                            } else {
                                0
                            };
                            ui.label(
                                RichText::new(format!(
                                    "Партий: {}   ·   Рекорд: {}   ·   Точность ответов: {}%",
                                    self.state.settings.games_played,
                                    format_rubles(self.state.settings.best_prize),
                                    acc
                                ))
                                .size(14.5)
                                .color(pal.accent),
                            );
                        }
                    });
                });
            });
    }

    fn render_playing_screen(&mut self, ctx: &egui::Context) {
        let pal = self.palette();

        // Right sidebar: Studio header badge + Prize Ladder
        egui::SidePanel::right("prize_ladder_panel")
            .resizable(false)
            .exact_width(245.0)
            .frame(
                Frame::new()
                    .fill(pal.bg)
                    .inner_margin(Margin {
                        left: 6,
                        right: 14,
                        top: 10,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| {
                self.render_right_column(ui, &pal);
            });

        // Main studio area
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(pal.bg)
                    .inner_margin(Margin {
                        left: 16,
                        right: 10,
                        top: 8,
                        bottom: 14,
                    }),
            )
            .show(ctx, |ui| {
                // Compact utility bar (Menu / Theme / Sound)
                ui.horizontal(|ui| {
                    let can_leave = !matches!(self.state.phase, AnswerPhase::Locked { .. });
                    if small_pill(ui, "← Меню", can_leave, &pal) {
                        self.state.screen = Screen::Start;
                    }
                    ui.add_space(6.0);
                    let next_theme_label = format!("Тема: {}", self.state.settings.theme.label());
                    if small_pill(ui, &next_theme_label, true, &pal) {
                        let idx = ThemeKind::ALL
                            .iter()
                            .position(|&t| t == self.state.settings.theme)
                            .unwrap_or(0);
                        let next = ThemeKind::ALL[(idx + 1) % ThemeKind::ALL.len()];
                        self.state.set_theme(next);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let sound_txt = if self.state.sound.enabled {
                            "Звук: Вкл"
                        } else {
                            "Звук: Выкл"
                        };
                        if small_pill(ui, sound_txt, true, &pal) {
                            self.state.toggle_sound();
                        }
                    });
                });

                ui.add_space(4.0);

                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    self.render_top_emblems_bar(ui, &pal);
                    ui.add_space(10.0);
                    self.render_question_and_answers(ui, &pal);
                });
            });
    }

    fn render_right_column(&self, ui: &mut egui::Ui, pal: &ThemePalette) {
        let (badge_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 102.0), Sense::hover());
        paint_studio_host_badge(
            ui.painter(),
            badge_rect,
            self.state.current_index + 1,
            self.state.guaranteed_prize(),
            pal,
        );

        ui.add_space(10.0);

        Frame::new()
            .fill(pal.box_fill)
            .stroke(Stroke::new(1.5, pal.border))
            .corner_radius(CornerRadius::same(3))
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
                        ui.painter()
                            .rect_filled(row_rect, CornerRadius::same(2), pal.accent_bar);
                    }

                    let row_color = if is_current {
                        pal.text_on_accent
                    } else if is_safe {
                        pal.text
                    } else {
                        pal.accent
                    };

                    let num_pos = Pos2::new(row_rect.min.x + 28.0, row_rect.center().y);
                    ui.painter().text(
                        num_pos,
                        egui::Align2::RIGHT_CENTER,
                        format!("{}", idx + 1),
                        FontId::proportional(16.0),
                        row_color,
                    );

                    if is_current || is_passed {
                        let dot_center = Pos2::new(row_rect.min.x + 44.0, row_rect.center().y);
                        let dot_color = if is_current {
                            if self.state.settings.theme.is_light() {
                                pal.text_on_accent
                            } else {
                                Color32::WHITE
                            }
                        } else {
                            pal.accent_dim
                        };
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

                    let amt_pos = Pos2::new(row_rect.min.x + 60.0, row_rect.center().y);
                    ui.painter().text(
                        amt_pos,
                        egui::Align2::LEFT_CENTER,
                        format_comma_amount(PRIZE_LADDER[idx]),
                        FontId::proportional(16.0),
                        row_color,
                    );
                }
            });
    }

    fn render_top_emblems_bar(&mut self, ui: &mut egui::Ui, pal: &ThemePalette) {
        let can_act = matches!(self.state.phase, AnswerPhase::Waiting);
        let avail_w = ui.available_width();
        let bar_h = 98.0;

        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, bar_h), Sense::hover());
        let cy = bar_rect.center().y;

        let logo_center = Pos2::new(bar_rect.min.x + 52.0, cy);
        paint_millionaire_logo(ui.painter(), logo_center, 46.0, self.state.bank.len(), pal);

        let r = 34.0;
        let gap = ((avail_w - 280.0) / 3.2).clamp(88.0, 145.0);
        let start_x = bar_rect.min.x + 170.0;

        let c1 = Pos2::new(start_x, cy);
        if self.circular_lifeline(
            ui,
            "top_5050",
            c1,
            r,
            !self.state.lifelines.fifty_fifty_used,
            can_act,
            LifelineIcon::FiftyFifty,
            pal,
        ) {
            self.state.use_fifty_fifty();
        }

        let c2 = Pos2::new(start_x + gap, cy);
        if self.circular_lifeline(
            ui,
            "top_phone",
            c2,
            r,
            !self.state.lifelines.phone_used,
            can_act,
            LifelineIcon::Phone,
            pal,
        ) {
            self.state.use_phone_friend();
        }

        let c3 = Pos2::new(start_x + gap * 2.0, cy);
        if self.circular_lifeline(
            ui,
            "top_audience",
            c3,
            r,
            !self.state.lifelines.audience_used,
            can_act,
            LifelineIcon::Audience,
            pal,
        ) {
            self.state.use_audience_poll();
        }

        let walk_amount = self.state.current_secured_walkaway();
        let bank_center = Pos2::new(bar_rect.max.x - 50.0, cy);
        let bank_rect = Rect::from_center_size(bank_center, Vec2::splat(60.0));
        let bank_resp = ui.interact(bank_rect, ui.make_persistent_id("top_banknote"), Sense::click());
        paint_banknote_icon(ui.painter(), bank_center, walk_amount > 0 && can_act, bank_resp.hovered(), pal);
        if walk_amount > 0 && can_act && bank_resp.clicked() {
            self.state.walk_away();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn circular_lifeline(
        &self,
        ui: &mut egui::Ui,
        id_salt: &str,
        center: Pos2,
        radius: f32,
        available: bool,
        can_act: bool,
        icon: LifelineIcon,
        pal: &ThemePalette,
    ) -> bool {
        let hit_rect = Rect::from_center_size(center, Vec2::splat(radius * 2.0));
        let resp = ui.interact(hit_rect, ui.make_persistent_id(id_salt), Sense::click());
        let enabled = available && can_act;
        let hovered = enabled && resp.hovered();

        let p = ui.painter();
        let ring_col = if hovered {
            pal.accent
        } else if available {
            pal.border
        } else {
            pal.border_dim
        };
        let fill_col = if hovered {
            pal.box_hover
        } else if available {
            pal.lifeline_fill
        } else {
            pal.bg_dark
        };
        let inner_col = if available {
            pal.lifeline_inner
        } else {
            pal.bg_dark
        };

        p.circle_filled(center, radius, fill_col);
        p.circle_filled(center, radius - 5.0, inner_col);
        p.circle_stroke(center, radius, Stroke::new(2.4, ring_col));

        let fg = if available {
            Color32::from_rgb(10, 14, 24)
        } else {
            pal.border_dim
        };

        match icon {
            LifelineIcon::FiftyFifty => {
                p.text(
                    Pos2::new(center.x - 10.0, center.y - 8.0),
                    egui::Align2::CENTER_CENTER,
                    "50",
                    FontId::proportional(14.5),
                    fg,
                );
                p.line_segment(
                    [
                        Pos2::new(center.x - 11.0, center.y + 11.0),
                        Pos2::new(center.x + 11.0, center.y - 11.0),
                    ],
                    Stroke::new(2.2, fg),
                );
                p.text(
                    Pos2::new(center.x + 10.0, center.y + 9.0),
                    egui::Align2::CENTER_CENTER,
                    "50",
                    FontId::proportional(14.5),
                    fg,
                );
            }
            LifelineIcon::Phone => {
                let body = Rect::from_center_size(Pos2::new(center.x, center.y + 3.0), Vec2::new(15.0, 26.0));
                p.rect_filled(body, CornerRadius::same(3), fg);
                p.line_segment(
                    [
                        Pos2::new(center.x + 4.0, body.min.y),
                        Pos2::new(center.x + 6.0, body.min.y - 8.0),
                    ],
                    Stroke::new(2.4, fg),
                );
                let scr = Rect::from_min_size(
                    Pos2::new(body.min.x + 3.0, body.min.y + 4.0),
                    Vec2::new(9.0, 8.0),
                );
                p.rect_filled(scr, CornerRadius::same(1), inner_col);
            }
            LifelineIcon::Audience => {
                for (dx, dy, scale) in [(-11.0, 2.0, 0.84), (11.0, 2.0, 0.84), (0.0, -2.0, 1.0)] {
                    let hc = Pos2::new(center.x + dx, center.y + dy - 7.0 * scale);
                    p.circle_filled(hc, 4.3 * scale, fg);
                    let sh = Rect::from_center_size(
                        Pos2::new(center.x + dx, center.y + dy + 6.0 * scale),
                        Vec2::new(10.5 * scale, 12.5 * scale),
                    );
                    p.rect_filled(sh, CornerRadius::same(4), fg);
                }
            }
        }

        if !available {
            let d = radius * 0.66;
            p.line_segment(
                [Pos2::new(center.x - d, center.y - d), Pos2::new(center.x + d, center.y + d)],
                Stroke::new(3.4, pal.wrong),
            );
            p.line_segment(
                [Pos2::new(center.x + d, center.y - d), Pos2::new(center.x - d, center.y + d)],
                Stroke::new(3.4, pal.wrong),
            );
        }

        enabled && resp.clicked()
    }

    fn render_question_and_answers(&mut self, ui: &mut egui::Ui, pal: &ThemePalette) {
        let Some(q) = self.state.current_question().cloned() else {
            return;
        };

        let avail_w = ui.available_width();

        // 1. Main Question Box (auto-expands for long questions, never clips)
        Frame::new()
            .fill(pal.box_fill)
            .stroke(Stroke::new(1.5, pal.border))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(22, 18))
            .show(ui, |ui| {
                ui.set_width((avail_w - 46.0).max(200.0));
                ui.set_min_height(92.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(&q.question)
                                .size(20.0)
                                .strong()
                                .color(pal.text),
                        )
                        .wrap(),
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
                            .color(pal.text_muted),
                    );
                });
            });

        ui.add_space(10.0);

        // 2. Current Winnings / Status Strip
        let secured = self.state.current_secured_walkaway();
        let strip_text = match self.state.phase {
            AnswerPhase::Locked { chosen, .. } => {
                format!("•  Ответ {} принят, проверяем...  •", OPTION_LABELS[chosen])
            }
            AnswerPhase::Revealed { is_correct: true, .. } => {
                format!(
                    "•  Верно! На счету {}  •",
                    format_rubles(PRIZE_LADDER[self.state.current_index])
                )
            }
            AnswerPhase::Revealed { is_correct: false, .. } => {
                format!(
                    "•  Мимо. Несгораемая сумма: {}  •",
                    format_rubles(self.state.guaranteed_prize())
                )
            }
            AnswerPhase::Waiting => {
                format!("•  {}  •", format_comma_amount(secured))
            }
        };
        let strip_color = match self.state.phase {
            AnswerPhase::Revealed { is_correct: true, .. } => pal.correct,
            AnswerPhase::Revealed { is_correct: false, .. } => pal.wrong,
            _ => pal.accent,
        };

        Frame::new()
            .fill(pal.box_fill)
            .stroke(Stroke::new(1.5, pal.border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(14, 9))
            .show(ui, |ui| {
                ui.set_width((avail_w - 30.0).max(200.0));
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(strip_text).size(18.5).strong().color(strip_color));
                });
            });

        // Optional lifeline cards (Audience poll / Friend hint)
        if self.state.audience_poll.is_some() || self.state.friend_hint.is_some() {
            ui.add_space(10.0);
            ui.horizontal_top(|ui| {
                if let Some(votes) = self.state.audience_poll {
                    self.render_audience_card(ui, votes, pal);
                }
                if let Some(hint) = &self.state.friend_hint {
                    if self.state.audience_poll.is_some() {
                        ui.add_space(10.0);
                    }
                    self.render_friend_card(ui, &hint.friend_name, &hint.message, pal);
                }
            });
        }

        ui.add_space(12.0);

        // 3. 2x2 Answer Grid with DYNAMIC UNIFORM HEIGHT across all 4 buttons!
        // Measure all 4 wrapped texts first so if any option wraps onto 2+ lines,
        // ALL 4 buttons stretch evenly and text NEVER overflows or gets clipped.
        let gap = 14.0;
        let btn_w = ((avail_w - gap) / 2.0).max(160.0);
        let text_font = FontId::proportional(15.5);
        // Reserve horizontal padding (16*2) + letter prefix "A:" + gap (~36px)
        let text_wrap_w = (btn_w - 68.0).max(90.0);

        let max_text_h = q
            .options
            .iter()
            .map(|opt| {
                ui.fonts(|f| {
                    f.layout(opt.clone(), text_font.clone(), pal.text, text_wrap_w)
                        .size()
                        .y
                })
            })
            .fold(0.0f32, f32::max);

        let btn_h = (max_text_h + 30.0).max(66.0);

        for row in 0..2 {
            let (row_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, btn_h), Sense::hover());
            let left_rect = Rect::from_min_size(row_rect.min, Vec2::new(btn_w, btn_h));
            let right_rect = Rect::from_min_size(
                Pos2::new(row_rect.min.x + btn_w + gap, row_rect.min.y),
                Vec2::new(btn_w, btn_h),
            );

            let left_idx = row * 2;
            let right_idx = row * 2 + 1;
            self.render_answer_button_at(
                ui,
                left_idx,
                &q.options[left_idx],
                q.correct,
                left_rect,
                &text_font,
                text_wrap_w,
                pal,
            );
            self.render_answer_button_at(
                ui,
                right_idx,
                &q.options[right_idx],
                q.correct,
                right_rect,
                &text_font,
                text_wrap_w,
                pal,
            );

            if row == 0 {
                ui.add_space(12.0);
            }
        }

        // 4. Explanation & Continue bar after reveal
        if let AnswerPhase::Revealed { is_correct, .. } = self.state.phase {
            ui.add_space(12.0);
            let border_col = if is_correct { pal.correct } else { pal.wrong };
            let next_label = if !is_correct {
                "К итогам →"
            } else if self.state.current_index + 1 >= self.state.questions.len() {
                "Забрать 3 000 000 ₽ →"
            } else {
                "Дальше →"
            };

            Frame::new()
                .fill(pal.box_fill)
                .stroke(Stroke::new(1.8, border_col))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width((avail_w - 30.0).max(200.0));
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width((avail_w - 220.0).max(160.0));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&q.explanation).size(13.5).color(pal.text),
                                )
                                .wrap(),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let next_btn = egui::Button::new(
                                RichText::new(next_label)
                                    .size(15.0)
                                    .strong()
                                    .color(pal.text_on_accent),
                            )
                            .fill(pal.accent_bar)
                            .corner_radius(CornerRadius::same(6))
                            .min_size(Vec2::new(170.0, 38.0));
                            if ui.add(next_btn).clicked() {
                                self.state.proceed_after_reveal();
                            }
                        });
                    });
                });
        }

        ui.add_space(14.0);

        // 5. Classic Bottom Action Bar
        self.render_bottom_action_bar(ui, pal);
    }

    #[allow(clippy::too_many_arguments)]
    fn render_answer_button_at(
        &mut self,
        ui: &mut egui::Ui,
        idx: usize,
        text: &str,
        correct_idx: usize,
        rect: Rect,
        text_font: &FontId,
        text_wrap_w: f32,
        pal: &ThemePalette,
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
            (pal.bg_dark, pal.border_dim, pal.border_dim, pal.border_dim)
        } else {
            match self.state.phase {
                AnswerPhase::Waiting => (
                    if hovered { pal.box_hover } else { pal.box_fill },
                    if hovered { pal.accent } else { pal.border },
                    pal.accent,
                    pal.text,
                ),
                AnswerPhase::Locked { chosen, .. } if chosen == idx => (
                    pal.locked,
                    Color32::WHITE,
                    pal.text_on_accent,
                    pal.text_on_accent,
                ),
                AnswerPhase::Locked { .. } => {
                    (pal.box_fill, pal.border, pal.accent_dim, pal.text_muted)
                }
                AnswerPhase::Revealed { chosen, is_correct } => {
                    if idx == correct_idx {
                        (pal.correct, Color32::WHITE, Color32::WHITE, Color32::WHITE)
                    } else if idx == chosen && !is_correct {
                        (pal.wrong, Color32::WHITE, Color32::WHITE, Color32::WHITE)
                    } else {
                        (pal.box_fill, pal.border_dim, pal.accent_dim, pal.text_muted)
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
            // Paint letter prefix ("A:") and wrapped galley centered vertically inside rect
            let letter_pos = Pos2::new(rect.min.x + 16.0, rect.center().y);
            ui.painter().text(
                letter_pos,
                egui::Align2::LEFT_CENTER,
                format!("{}:", OPTION_LABELS[idx]),
                FontId::proportional(18.0),
                label_col,
            );

            let galley = ui.fonts(|f| {
                f.layout(text.to_owned(), text_font.clone(), text_col, text_wrap_w)
            });
            let galley_pos = Pos2::new(
                rect.min.x + 48.0,
                (rect.center().y - galley.size().y * 0.5).max(rect.min.y + 8.0),
            );
            ui.painter().galley(galley_pos, galley, text_col);
        }

        if can_click && response.clicked() {
            self.state.select_answer(idx);
        }
    }

    fn render_bottom_action_bar(&mut self, ui: &mut egui::Ui, pal: &ThemePalette) {
        let can_act = matches!(self.state.phase, AnswerPhase::Waiting);

        ui.horizontal(|ui| {
            if classic_button(
                ui,
                "50/50",
                84.0,
                40.0,
                !self.state.lifelines.fifty_fifty_used && can_act,
                pal,
            ) {
                self.state.use_fifty_fifty();
            }
            ui.add_space(8.0);
            if classic_button(
                ui,
                "Звонок другу",
                148.0,
                40.0,
                !self.state.lifelines.phone_used && can_act,
                pal,
            ) {
                self.state.use_phone_friend();
            }
            ui.add_space(8.0);
            if classic_button(
                ui,
                "Помощь зала",
                148.0,
                40.0,
                !self.state.lifelines.audience_used && can_act,
                pal,
            ) {
                self.state.use_audience_poll();
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let walk_enabled = self.state.current_secured_walkaway() > 0 && can_act;
                if classic_button(ui, "Беру деньги!", 150.0, 40.0, walk_enabled, pal) {
                    self.state.walk_away();
                }
            });
        });
    }

    fn render_audience_card(&self, ui: &mut egui::Ui, votes: [u8; 4], pal: &ThemePalette) {
        Frame::new()
            .fill(pal.box_fill)
            .stroke(Stroke::new(1.3, pal.border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(225.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Помощь зала").size(13.5).strong().color(pal.accent));
                    ui.add_space(4.0);
                    for i in 0..4 {
                        let pct = votes[i];
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{}:", OPTION_LABELS[i]))
                                    .size(13.0)
                                    .strong()
                                    .color(pal.accent),
                            );
                            let bar_max = 120.0;
                            let bar_w = (bar_max * (pct as f32 / 100.0)).max(2.0);
                            let (bar_rect, _) =
                                ui.allocate_exact_size(Vec2::new(bar_max, 11.0), Sense::hover());
                            ui.painter().rect_filled(bar_rect, CornerRadius::same(3), pal.bg_dark);
                            let filled = Rect::from_min_size(
                                bar_rect.min,
                                Vec2::new(bar_w, bar_rect.height()),
                            );
                            ui.painter().rect_filled(filled, CornerRadius::same(3), pal.accent_bar);
                            ui.label(
                                RichText::new(format!("{:>3}%", pct))
                                    .size(12.5)
                                    .color(pal.text),
                            );
                        });
                    }
                });
            });
    }

    fn render_friend_card(
        &self,
        ui: &mut egui::Ui,
        friend_name: &str,
        message: &str,
        pal: &ThemePalette,
    ) {
        Frame::new()
            .fill(pal.box_fill)
            .stroke(Stroke::new(1.3, pal.border))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_min_width(245.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("Звонок другу · {friend_name}"))
                            .size(13.5)
                            .strong()
                            .color(pal.accent),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(RichText::new(message).size(13.5).color(pal.text)).wrap(),
                    );
                });
            });
    }

    fn render_game_over_screen(&mut self, ctx: &egui::Context) {
        let pal = self.palette();
        egui::CentralPanel::default()
            .frame(Frame::new().fill(pal.bg).inner_margin(Margin::same(28)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(42.0);

                    let (headline, sub, accent) = match self.state.outcome {
                        Some(Outcome::WonGrandPrize) => (
                            "ПОБЕДА! ВЫ ВЗЯЛИ 3 000 000 ₽",
                            "Все 15 вопросов пройдены без единой ошибки.",
                            pal.accent,
                        ),
                        Some(Outcome::WalkedAway) => (
                            "ВЫ ЗАБРАЛИ ДЕНЬГИ",
                            "Вовремя остановиться тоже нужно уметь.",
                            pal.correct,
                        ),
                        _ => (
                            "ПАРТИЯ ОКОНЧЕНА",
                            "В следующий раз попадётся другой набор вопросов.",
                            pal.wrong,
                        ),
                    };

                    ui.label(RichText::new(headline).size(32.0).strong().color(accent));
                    ui.add_space(8.0);
                    ui.label(RichText::new(sub).size(16.5).color(pal.text));

                    ui.add_space(24.0);

                    Frame::new()
                        .fill(pal.box_fill)
                        .stroke(Stroke::new(2.0, pal.border))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::symmetric(44, 24))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("ИТОГОВЫЙ ВЫИГРЫШ")
                                        .size(14.5)
                                        .strong()
                                        .color(pal.text_muted),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format_rubles(self.state.final_prize))
                                        .size(44.0)
                                        .strong()
                                        .color(pal.accent),
                                );
                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Верных ответов: {} из 15   ·   Лучший результат: {}",
                                        self.state.answered_correctly_in_run,
                                        format_rubles(self.state.settings.best_prize)
                                    ))
                                    .size(15.0)
                                    .color(pal.text),
                                );
                            });
                        });

                    ui.add_space(28.0);

                    ui.horizontal(|ui| {
                        ui.add_space((ui.available_width() - 436.0).max(0.0) / 2.0);

                        let again_btn = egui::Button::new(
                            RichText::new("СЫГРАТЬ ЕЩЁ")
                                .size(17.0)
                                .strong()
                                .color(pal.text_on_accent),
                        )
                        .fill(pal.accent_bar)
                        .stroke(Stroke::new(1.5, pal.text))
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
                                .color(pal.accent),
                        )
                        .fill(pal.box_fill)
                        .stroke(Stroke::new(1.5, pal.border))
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
        self.sync_visuals(ctx);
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

fn small_pill(ui: &mut egui::Ui, label: &str, enabled: bool, pal: &ThemePalette) -> bool {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(12.5)
            .color(if enabled { pal.text } else { pal.text_muted }),
    )
    .fill(pal.box_fill)
    .stroke(Stroke::new(1.0, pal.border))
    .corner_radius(CornerRadius::same(6));
    ui.add_enabled(enabled, btn).clicked()
}

fn classic_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    height: f32,
    enabled: bool,
    pal: &ThemePalette,
) -> bool {
    let text_col = if enabled { pal.accent } else { pal.border_dim };
    let border_col = if enabled { pal.border } else { pal.border_dim };
    let btn = egui::Button::new(RichText::new(label).size(15.0).strong().color(text_col))
        .fill(pal.box_fill)
        .stroke(Stroke::new(1.5, border_col))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(width, height));
    ui.add_enabled(enabled, btn).clicked()
}

fn open_questions_file(path: Option<&std::path::Path>) {
    let Some(p) = path else {
        return;
    };
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer")
            .arg("/select,")
            .arg(p)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = p;
    }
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

fn paint_millionaire_logo(
    p: &egui::Painter,
    center: Pos2,
    radius: f32,
    total_q: usize,
    pal: &ThemePalette,
) {
    p.circle_filled(center, radius, Color32::from_rgb(38, 22, 82));
    p.circle_stroke(center, radius, Stroke::new(2.5, pal.border));
    p.circle_filled(center, radius * 0.80, Color32::from_rgb(18, 12, 48));
    p.circle_stroke(center, radius * 0.80, Stroke::new(1.6, pal.accent));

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

    let band = Rect::from_center_size(center, Vec2::new(radius * 1.92, radius * 0.42));
    p.rect_filled(band, CornerRadius::same(4), Color32::from_rgb(14, 24, 58));
    p.rect_stroke(
        band,
        CornerRadius::same(4),
        Stroke::new(1.5, pal.accent),
        StrokeKind::Inside,
    );

    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        "МИЛЛИОНЕРОМ",
        FontId::proportional((radius * 0.24).max(10.0)),
        Color32::WHITE,
    );
    p.text(
        Pos2::new(center.x, center.y - radius * 0.89),
        egui::Align2::CENTER_CENTER,
        "КТО ХОЧЕТ СТАТЬ",
        FontId::proportional((radius * 0.15).max(8.0)),
        Color32::from_rgb(245, 197, 66),
    );
    p.text(
        Pos2::new(center.x, center.y + radius * 0.89),
        egui::Align2::CENTER_CENTER,
        format!("КОД · {total_q}"),
        FontId::proportional((radius * 0.15).max(8.0)),
        Color32::from_rgb(245, 197, 66),
    );
}

fn paint_banknote_icon(
    p: &egui::Painter,
    center: Pos2,
    enabled: bool,
    hovered: bool,
    pal: &ThemePalette,
) {
    let col = if hovered {
        Color32::from_rgb(112, 224, 134)
    } else if enabled {
        Color32::from_rgb(76, 186, 102)
    } else {
        Color32::from_rgb(72, 92, 86)
    };
    let rect = Rect::from_center_size(center, Vec2::new(34.0, 44.0));
    p.rect_filled(rect, CornerRadius::same(5), col);
    p.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(2.0, if hovered { pal.accent } else { pal.border }),
        StrokeKind::Inside,
    );
    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        "₽",
        FontId::proportional(22.0),
        Color32::BLACK,
    );
}

fn paint_studio_host_badge(
    p: &egui::Painter,
    rect: Rect,
    question_num: usize,
    guaranteed: u32,
    pal: &ThemePalette,
) {
    p.rect_filled(rect, CornerRadius::same(4), pal.bg_dark);
    p.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.5, pal.border),
        StrokeKind::Inside,
    );

    let c = Pos2::new(rect.center().x, rect.min.y + 34.0);
    p.circle_filled(c, 22.0, pal.box_fill);
    p.circle_stroke(c, 22.0, Stroke::new(1.8, pal.accent));
    p.text(
        c,
        egui::Align2::CENTER_CENTER,
        format!("{}/15", question_num),
        FontId::proportional(14.0),
        pal.accent,
    );

    p.text(
        Pos2::new(rect.center().x, rect.max.y - 26.0),
        egui::Align2::CENTER_CENTER,
        "ПРОГРАММИРОВАНИЕ",
        FontId::proportional(12.0),
        pal.text,
    );
    p.text(
        Pos2::new(rect.center().x, rect.max.y - 10.0),
        egui::Align2::CENTER_CENTER,
        format!("Несгораемая: {}", format_rubles(guaranteed)),
        FontId::proportional(11.5),
        pal.accent,
    );
}

fn apply_theme_visuals(ctx: &egui::Context, theme: ThemeKind) {
    let pal = theme.palette();
    let mut visuals = if theme.is_light() {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.window_fill = pal.bg;
    visuals.panel_fill = pal.bg;
    visuals.override_text_color = Some(pal.text);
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
