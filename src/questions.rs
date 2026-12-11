use rand::seq::SliceRandom;
use rand::Rng;
use serde::Deserialize;
use std::path::PathBuf;

pub const EMBEDDED_QUESTIONS_JSON: &str = include_str!("../data/questions.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Question {
    pub id: u32,
    pub difficulty: u8,
    pub topic: String,
    pub question: String,
    pub options: [String; 4],
    pub correct: usize,
    pub explanation: String,
}

#[derive(Debug, Clone)]
pub struct LoadedBank {
    pub questions: Vec<Question>,
    pub source_path: Option<PathBuf>,
    pub status_note: String,
}

impl Question {
    /// Returns a copy of the question with its 4 answer options randomly shuffled
    /// and `correct` updated to match the new position.
    pub fn with_shuffled_options<R: Rng + ?Sized>(&self, rng: &mut R) -> Self {
        let mut indices = [0usize, 1, 2, 3];
        indices.shuffle(rng);

        let new_options = std::array::from_fn(|i| self.options[indices[i]].clone());
        let new_correct = indices
            .iter()
            .position(|&orig| orig == self.correct)
            .expect("valid correct index 0..4");

        Self {
            id: self.id,
            difficulty: self.difficulty,
            topic: self.topic.clone(),
            question: self.question.clone(),
            options: new_options,
            correct: new_correct,
            explanation: self.explanation.clone(),
        }
    }
}

pub fn load_embedded_bank() -> Vec<Question> {
    serde_json::from_str(EMBEDDED_QUESTIONS_JSON)
        .expect("Embedded questions.json must be valid JSON")
}

/// Searches for an external `questions.json` file (next to the exe, in `./data/`,
/// or in `%APPDATA%\MillionaireProgramming\questions.json`).
/// If none exists yet, exports the default bank to a writable location so the user
/// can edit or expand questions anytime, and falls back to the built-in bank on error.
pub fn load_question_bank_external() -> LoadedBank {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("questions.json"));
            candidates.push(dir.join("data").join("questions.json"));
        }
    }
    candidates.push(PathBuf::from("questions.json"));
    candidates.push(PathBuf::from("data").join("questions.json"));

    if let Ok(appdata) = std::env::var("APPDATA") {
        candidates.push(
            PathBuf::from(appdata)
                .join("MillionaireProgramming")
                .join("questions.json"),
        );
    }

    for path in &candidates {
        if path.is_file() {
            match std::fs::read_to_string(path)
                .ok()
                .and_then(|txt| serde_json::from_str::<Vec<Question>>(&txt).ok())
            {
                Some(qs) if qs.len() >= 15 && qs.iter().all(|q| q.correct < 4) => {
                    return LoadedBank {
                        questions: qs,
                        source_path: Some(path.clone()),
                        status_note: format!("Файл: {}", path.display()),
                    };
                }
                _ => {
                    return LoadedBank {
                        questions: load_embedded_bank(),
                        source_path: Some(path.clone()),
                        status_note: format!(
                            "Ошибка чтения {} — загружена встроенная база",
                            path.display()
                        ),
                    };
                }
            }
        }
    }

    // No external file found: write default questions.json to AppData so the user can edit it
    let exported = export_default_questions_file();
    let note = match &exported {
        Some(p) => format!("Создан файл: {}", p.display()),
        None => "Встроенная база".to_string(),
    };
    LoadedBank {
        questions: load_embedded_bank(),
        source_path: exported,
        status_note: note,
    }
}

fn export_default_questions_file() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let next_to_exe = dir.join("questions.json");
            if std::fs::write(&next_to_exe, EMBEDDED_QUESTIONS_JSON).is_ok() {
                return Some(next_to_exe);
            }
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("MillionaireProgramming");
        if std::fs::create_dir_all(&dir).is_ok() {
            let p = dir.join("questions.json");
            if std::fs::write(&p, EMBEDDED_QUESTIONS_JSON).is_ok() {
                return Some(p);
            }
        }
    }
    None
}

/// Selects 15 questions for a single Millionaire session:
/// 5 easy (difficulty 1), 5 medium (difficulty 2), 5 hard (difficulty 3).
/// If a custom external file has fewer than 5 in a tier, fills remaining slots
/// from unused questions in the bank so custom files always work cleanly.
pub fn pick_game_questions<R: Rng + ?Sized>(bank: &[Question], rng: &mut R) -> Vec<Question> {
    let mut selected = Vec::with_capacity(15);
    let mut used_ids = std::collections::HashSet::new();

    for diff in 1..=3 {
        let mut pool: Vec<&Question> = bank.iter().filter(|q| q.difficulty == diff).collect();
        pool.shuffle(rng);
        for q in pool.into_iter().take(5) {
            used_ids.insert(q.id);
            selected.push(q.with_shuffled_options(rng));
        }
    }

    if selected.len() < 15 {
        let mut rest: Vec<&Question> = bank.iter().filter(|q| !used_ids.contains(&q.id)).collect();
        rest.shuffle(rng);
        for q in rest.into_iter().take(15 - selected.len()) {
            selected.push(q.with_shuffled_options(rng));
        }
    }

    selected
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn bank_has_exactly_400_valid_unique_questions() {
        let bank = load_embedded_bank();
        assert_eq!(bank.len(), 400, "Question bank must contain exactly 400 questions");

        let mut ids = HashSet::new();
        let mut texts = HashSet::new();
        let mut by_diff = [0usize; 4];

        for q in &bank {
            assert!(ids.insert(q.id), "Duplicate question id: {}", q.id);
            assert!(
                texts.insert(q.question.trim().to_lowercase()),
                "Duplicate question text: {}",
                q.question
            );
            assert!((1..=3).contains(&q.difficulty), "Invalid difficulty for id {}", q.id);
            assert!(q.correct < 4, "Invalid correct index for id {}", q.id);
            assert!(!q.topic.trim().is_empty(), "Empty topic for id {}", q.id);
            assert!(!q.explanation.trim().is_empty(), "Empty explanation for id {}", q.id);

            let mut opt_set = HashSet::new();
            for opt in &q.options {
                assert!(!opt.trim().is_empty(), "Empty option in id {}", q.id);
                assert!(
                    opt_set.insert(opt.trim().to_lowercase()),
                    "Duplicate option in id {}",
                    q.id
                );
            }
            by_diff[q.difficulty as usize] += 1;
        }

        assert!(by_diff[1] >= 130, "Need >=130 easy questions, got {}", by_diff[1]);
        assert!(by_diff[2] >= 130, "Need >=130 medium questions, got {}", by_diff[2]);
        assert!(by_diff[3] >= 130, "Need >=130 hard questions, got {}", by_diff[3]);
    }

    #[test]
    fn pick_game_questions_returns_15_ordered_by_difficulty() {
        let bank = load_embedded_bank();
        let mut rng = rand::thread_rng();
        let session = pick_game_questions(&bank, &mut rng);

        assert_eq!(session.len(), 15);
        for (i, q) in session.iter().enumerate() {
            let expected_diff = (i / 5 + 1) as u8;
            assert_eq!(q.difficulty, expected_diff);
            assert!(q.correct < 4);
        }
    }
}
