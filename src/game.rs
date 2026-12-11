use crate::questions::{load_question_bank_external, pick_game_questions, LoadedBank, Question};
use crate::sound::{SoundCue, SoundEngine};
use crate::themes::{AppSettings, ThemeKind};
use rand::seq::SliceRandom;
use rand::Rng;
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub const PRIZE_LADDER: [u32; 15] = [
    500,
    1_000,
    2_000,
    3_000,
    5_000,
    10_000,
    15_000,
    25_000,
    50_000,
    100_000,
    200_000,
    400_000,
    800_000,
    1_500_000,
    3_000_000,
];

/// 0-based indices of guaranteed safe-haven milestones (5 000 ₽ and 100 000 ₽).
pub const SAFE_HAVENS: [usize; 2] = [4, 9];

pub const LOCK_REVEAL_DELAY: Duration = Duration::from_millis(1000);

pub const OPTION_LABELS: [&str; 4] = ["A", "B", "C", "D"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Start,
    Playing,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    WonGrandPrize,
    WalkedAway,
    WrongAnswer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerPhase {
    Waiting,
    Locked { chosen: usize, locked_at: Instant },
    Revealed { chosen: usize, is_correct: bool },
}

#[derive(Debug, Clone)]
pub struct FriendHint {
    pub friend_name: String,
    pub message: String,
    pub suggested_index: usize,
    pub confidence_pct: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Lifelines {
    pub fifty_fifty_used: bool,
    pub audience_used: bool,
    pub phone_used: bool,
}

pub struct GameState {
    pub bank: Vec<Question>,
    pub bank_path: Option<PathBuf>,
    pub bank_status: String,
    pub settings: AppSettings,
    pub sound: SoundEngine,
    pub screen: Screen,
    pub questions: Vec<Question>,
    pub current_index: usize,
    pub phase: AnswerPhase,
    pub lifelines: Lifelines,
    pub eliminated: [bool; 4],
    pub audience_poll: Option<[u8; 4]>,
    pub friend_hint: Option<FriendHint>,
    pub outcome: Option<Outcome>,
    pub final_prize: u32,
    pub answered_correctly_in_run: usize,
}

impl GameState {
    pub fn new() -> Self {
        let loaded = load_question_bank_external();
        let settings = AppSettings::load();
        let sound = SoundEngine::new(settings.sound_enabled);
        Self::from_loaded(loaded, settings, sound)
    }

    fn from_loaded(loaded: LoadedBank, settings: AppSettings, sound: SoundEngine) -> Self {
        Self {
            bank: loaded.questions,
            bank_path: loaded.source_path,
            bank_status: loaded.status_note,
            settings,
            sound,
            screen: Screen::Start,
            questions: Vec::new(),
            current_index: 0,
            phase: AnswerPhase::Waiting,
            lifelines: Lifelines::default(),
            eliminated: [false; 4],
            audience_poll: None,
            friend_hint: None,
            outcome: None,
            final_prize: 0,
            answered_correctly_in_run: 0,
        }
    }

    pub fn reload_questions(&mut self) {
        let loaded = load_question_bank_external();
        self.bank = loaded.questions;
        self.bank_path = loaded.source_path;
        self.bank_status = loaded.status_note;
    }

    pub fn set_theme(&mut self, theme: ThemeKind) {
        self.settings.theme = theme;
        self.settings.save();
    }

    pub fn toggle_sound(&mut self) {
        self.sound.enabled = !self.sound.enabled;
        self.settings.sound_enabled = self.sound.enabled;
        self.settings.save();
        if self.sound.enabled {
            self.sound.play(SoundCue::Lifeline);
        }
    }

    pub fn start_new_game(&mut self) {
        let mut rng = rand::thread_rng();
        self.questions = pick_game_questions(&self.bank, &mut rng);
        self.current_index = 0;
        self.phase = AnswerPhase::Waiting;
        self.lifelines = Lifelines::default();
        self.eliminated = [false; 4];
        self.audience_poll = None;
        self.friend_hint = None;
        self.outcome = None;
        self.final_prize = 0;
        self.answered_correctly_in_run = 0;
        self.screen = Screen::Playing;
        self.sound.play(SoundCue::Start);
    }

    pub fn current_question(&self) -> Option<&Question> {
        self.questions.get(self.current_index)
    }

    pub fn current_secured_walkaway(&self) -> u32 {
        if self.answered_correctly_in_run == 0 {
            0
        } else {
            PRIZE_LADDER[self.answered_correctly_in_run - 1]
        }
    }

    pub fn guaranteed_prize(&self) -> u32 {
        let mut guaranteed = 0;
        for &safe_idx in &SAFE_HAVENS {
            if self.answered_correctly_in_run > safe_idx {
                guaranteed = PRIZE_LADDER[safe_idx];
            }
        }
        guaranteed
    }

    pub fn select_answer(&mut self, idx: usize) {
        if self.screen != Screen::Playing || idx >= 4 || self.eliminated[idx] {
            return;
        }
        if !matches!(self.phase, AnswerPhase::Waiting) {
            return;
        }
        self.phase = AnswerPhase::Locked {
            chosen: idx,
            locked_at: Instant::now(),
        };
        self.sound.play(SoundCue::Lock);
    }

    pub fn tick(&mut self) -> bool {
        if let AnswerPhase::Locked { chosen, locked_at } = self.phase {
            if locked_at.elapsed() >= LOCK_REVEAL_DELAY {
                let is_correct = self
                    .current_question()
                    .map(|q| q.correct == chosen)
                    .unwrap_or(false);
                self.settings.total_answered += 1;
                if is_correct {
                    self.answered_correctly_in_run = self.current_index + 1;
                    self.settings.total_correct += 1;
                    self.sound.play(SoundCue::Correct);
                } else {
                    self.sound.play(SoundCue::Wrong);
                }
                self.settings.save();
                self.phase = AnswerPhase::Revealed { chosen, is_correct };
                return false;
            }
            return true;
        }
        false
    }

    pub fn proceed_after_reveal(&mut self) {
        let AnswerPhase::Revealed { is_correct, .. } = self.phase else {
            return;
        };

        if !is_correct {
            let prize = self.guaranteed_prize();
            self.finish_game(Outcome::WrongAnswer, prize);
            return;
        }

        if self.current_index + 1 >= self.questions.len() {
            let grand = *PRIZE_LADDER.last().unwrap_or(&3_000_000);
            self.sound.play(SoundCue::Victory);
            self.finish_game(Outcome::WonGrandPrize, grand);
        } else {
            self.current_index += 1;
            self.phase = AnswerPhase::Waiting;
            self.eliminated = [false; 4];
            self.audience_poll = None;
            self.friend_hint = None;
        }
    }

    pub fn walk_away(&mut self) {
        if self.screen != Screen::Playing || !matches!(self.phase, AnswerPhase::Waiting) {
            return;
        }
        let prize = self.current_secured_walkaway();
        if prize == 0 {
            return;
        }
        self.sound.play(SoundCue::Victory);
        self.finish_game(Outcome::WalkedAway, prize);
    }

    fn finish_game(&mut self, outcome: Outcome, prize: u32) {
        self.outcome = Some(outcome);
        self.final_prize = prize;
        self.settings.games_played += 1;
        if prize > self.settings.best_prize {
            self.settings.best_prize = prize;
        }
        self.settings.save();
        self.screen = Screen::GameOver;
    }

    pub fn use_fifty_fifty(&mut self) {
        if self.lifelines.fifty_fifty_used || !matches!(self.phase, AnswerPhase::Waiting) {
            return;
        }
        let Some(q) = self.current_question() else {
            return;
        };
        let mut wrong: Vec<usize> = (0..4).filter(|&i| i != q.correct).collect();
        let mut rng = rand::thread_rng();
        wrong.shuffle(&mut rng);
        for &idx in wrong.iter().take(2) {
            self.eliminated[idx] = true;
        }
        self.lifelines.fifty_fifty_used = true;
        self.sound.play(SoundCue::Lifeline);
    }

    pub fn use_audience_poll(&mut self) {
        if self.lifelines.audience_used || !matches!(self.phase, AnswerPhase::Waiting) {
            return;
        }
        let Some(q) = self.current_question().cloned() else {
            return;
        };
        let mut rng = rand::thread_rng();
        let active: Vec<usize> = (0..4).filter(|&i| !self.eliminated[i]).collect();

        let correct_share: u8 = match q.difficulty {
            1 => rng.gen_range(62..=84),
            2 => rng.gen_range(46..=68),
            _ => rng.gen_range(34..=56),
        };

        let mut votes = [0u8; 4];
        votes[q.correct] = correct_share;

        let others: Vec<usize> = active.into_iter().filter(|&i| i != q.correct).collect();
        let mut remaining = 100u8.saturating_sub(correct_share);

        for (pos, &idx) in others.iter().enumerate() {
            if pos + 1 == others.len() {
                votes[idx] = remaining;
            } else if remaining > 0 {
                let share = rng.gen_range(0..=remaining);
                votes[idx] = share;
                remaining -= share;
            }
        }

        self.audience_poll = Some(votes);
        self.lifelines.audience_used = true;
        self.sound.play(SoundCue::Lifeline);
    }

    pub fn use_phone_friend(&mut self) {
        if self.lifelines.phone_used || !matches!(self.phase, AnswerPhase::Waiting) {
            return;
        }
        let Some(q) = self.current_question().cloned() else {
            return;
        };
        let mut rng = rand::thread_rng();
        let active_wrong: Vec<usize> = (0..4)
            .filter(|&i| !self.eliminated[i] && i != q.correct)
            .collect();

        let accuracy_chance = match q.difficulty {
            1 => 0.82,
            2 => 0.70,
            _ => 0.58,
        };

        let picks_correct = rng.gen_bool(accuracy_chance) || active_wrong.is_empty();
        let suggested = if picks_correct {
            q.correct
        } else {
            *active_wrong.choose(&mut rng).unwrap_or(&q.correct)
        };

        // Even when the friend is wrong, ~45% of the time they sound very confident!
        let confidence: u8 = if picks_correct {
            match q.difficulty {
                1 => rng.gen_range(85..=98),
                2 => rng.gen_range(72..=92),
                _ => rng.gen_range(58..=85),
            }
        } else if rng.gen_bool(0.45) {
            rng.gen_range(86..=97)
        } else {
            rng.gen_range(55..=80)
        };

        let friends = [
            "Алексей (бэкенд)",
            "Мария (тимлид)",
            "Дмитрий (алгоритмы)",
            "Ольга (архитектор)",
        ];
        let friend_name = (*friends.choose(&mut rng).unwrap_or(&friends[0])).to_string();
        let letter = OPTION_LABELS[suggested];
        let option_text = &q.options[suggested];

        let message = if confidence >= 85 {
            let templates = [
                format!("«Привет! Тут точно {letter} («{option_text}»). Уверен на {confidence}%.»"),
                format!("«Без сомнений, это {letter} («{option_text}»), даю {confidence}%!»"),
                format!("«Недавно с этим сталкивался: точно {letter} («{option_text}»). Уверен на {confidence}%.»"),
            ];
            templates.choose(&mut rng).unwrap().clone()
        } else if confidence >= 70 {
            format!(
                "«Похоже на {letter} («{option_text}»). Не на сто процентов, где-то {confidence}%.»"
            )
        } else {
            format!(
                "«Сходу тяжело сказать, но я бы ткнул в {letter} («{option_text}»). Где-то {confidence}%.»"
            )
        };

        self.friend_hint = Some(FriendHint {
            friend_name,
            message,
            suggested_index: suggested,
            confidence_pct: confidence,
        });
        self.lifelines.phone_used = true;
        self.sound.play(SoundCue::Lifeline);
    }
}

pub fn format_rubles(amount: u32) -> String {
    let s = amount.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(b as char);
    }
    out.push_str(" ₽");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::questions::load_embedded_bank;

    fn test_game() -> GameState {
        let loaded = LoadedBank {
            questions: load_embedded_bank(),
            source_path: None,
            status_note: "test".to_string(),
        };
        let mut settings = AppSettings::default();
        settings.sound_enabled = false;
        GameState::from_loaded(loaded, settings, SoundEngine::new(false))
    }

    #[test]
    fn format_rubles_inserts_spaces() {
        assert_eq!(format_rubles(0), "0 ₽");
        assert_eq!(format_rubles(500), "500 ₽");
        assert_eq!(format_rubles(5_000), "5 000 ₽");
        assert_eq!(format_rubles(100_000), "100 000 ₽");
        assert_eq!(format_rubles(3_000_000), "3 000 000 ₽");
    }

    #[test]
    fn fifty_fifty_eliminates_two_wrong_answers() {
        let mut game = test_game();
        game.start_new_game();
        let correct = game.current_question().unwrap().correct;
        game.use_fifty_fifty();

        assert!(game.lifelines.fifty_fifty_used);
        assert!(!game.eliminated[correct]);
        assert_eq!(game.eliminated.iter().filter(|&&e| e).count(), 2);
    }

    #[test]
    fn audience_poll_sums_to_100() {
        let mut game = test_game();
        game.start_new_game();
        game.use_fifty_fifty();
        game.use_audience_poll();

        let poll = game.audience_poll.expect("poll must be generated");
        let sum: u32 = poll.iter().map(|&v| v as u32).sum();
        assert_eq!(sum, 100);
        for i in 0..4 {
            if game.eliminated[i] {
                assert_eq!(poll[i], 0);
            }
        }
    }

    #[test]
    fn safe_havens_protect_winnings() {
        let mut game = test_game();
        game.start_new_game();
        assert_eq!(game.guaranteed_prize(), 0);

        game.answered_correctly_in_run = 5;
        assert_eq!(game.guaranteed_prize(), 5_000);

        game.answered_correctly_in_run = 10;
        assert_eq!(game.guaranteed_prize(), 100_000);
    }
}
