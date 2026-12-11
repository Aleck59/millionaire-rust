use rand::seq::SliceRandom;
use rand::Rng;
use serde::Deserialize;

const QUESTIONS_JSON: &str = include_str!("../data/questions.json");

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

pub fn load_question_bank() -> Vec<Question> {
    serde_json::from_str(QUESTIONS_JSON).expect("Embedded questions.json must be valid JSON")
}

/// Selects 15 questions for a single Millionaire session:
/// 5 easy (difficulty 1), 5 medium (difficulty 2), 5 hard (difficulty 3),
/// with randomized order within each tier and shuffled answer choices.
pub fn pick_game_questions<R: Rng + ?Sized>(bank: &[Question], rng: &mut R) -> Vec<Question> {
    let mut selected = Vec::with_capacity(15);

    for diff in 1..=3 {
        let mut pool: Vec<&Question> = bank.iter().filter(|q| q.difficulty == diff).collect();
        pool.shuffle(rng);
        for q in pool.into_iter().take(5) {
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
        let bank = load_question_bank();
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
        let bank = load_question_bank();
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
