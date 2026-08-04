use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct GameState {
    pub running: bool,
    pub word_length: usize,
    pub rubrick: String,
    pub wrong: String,
    pub remain: usize,
    pub definition: Option<String>,
}

pub struct HangmanEngine {
    word: Option<String>,
    definition: Option<String>,
    rubrick: Vec<char>,
    wrong: Vec<char>,
    tried: HashSet<char>,
    max_guesses: usize,
    remain: usize,
    running: bool,
}

#[derive(Debug)]
pub enum GuessOutcome {
    AlreadyGuessed(char),
    LetterHit { letter: char, remaining_guesses: usize },
    LetterMiss { letter: char, remaining_guesses: usize },
    FullWordMiss { guess: String, remaining_guesses: usize},
    GameOver { win: bool, word: String, definition: Option<String> },
    Ignored, // Junk input, empty string, or game not running
}

impl HangmanEngine {
    pub fn new(max_guesses: usize) -> Self {
        Self {
            word: None,
            definition: None,
            rubrick: Vec::new(),
            wrong: Vec::new(),
            tried: HashSet::new(),
            max_guesses,
            remain: max_guesses,
            running: false,
        }
    }

    pub fn start_game(&mut self, target_word: String, definition: String) {
        let goal = target_word.trim().to_lowercase();
        self.definition = Some(definition);
        
        // Setup initial hidden rubrick
        self.rubrick = goal.chars().map(|c| {
            if c.is_alphabetic() { '_' } else { c }
        }).collect();
        
        self.word = Some(goal);
        self.wrong.clear();
        self.tried.clear();
        self.remain = self.max_guesses;
        self.running = true;
    }

    pub fn process_guess(&mut self, raw_guess: &str) -> GuessOutcome{
        if !self.running {
            // No execution currently running."
            return GuessOutcome::Ignored;
        }

        let Some(ref word) = self.word.clone() else {
            // No goal word set
            return GuessOutcome::Ignored;
        };
        
        let guess: String = raw_guess.trim().to_lowercase();
        let guess_len: usize = guess.chars().count();
        let goal_len: usize = word.chars().count();

        let outcome: GuessOutcome = match guess_len {
            1 => self.handle_letter_guess(&guess, &word),
            len if len == goal_len => {
                self.handle_word_guess(&guess, &word)
            },
            _ => GuessOutcome::Ignored
        };

        if matches!(outcome, GuessOutcome::GameOver { .. }) {
            self.running = false;
        }

        return outcome;
    } 

    fn handle_letter_guess(&mut self, guess: &str, word: &str) -> GuessOutcome{
        let c = guess.chars().next().unwrap();

        if !c.is_alphabetic() {
            return GuessOutcome::Ignored;
        }

        if self.tried.contains(&c){
            return GuessOutcome::AlreadyGuessed(c)
        }

        self.tried.insert(c);

        let mut hit: bool = false;
        for (i, ch) in word.chars().enumerate() {
            if ch == c {
                self.rubrick[i] = c;
                hit = true;
            }
        }

        if hit {
            if !self.rubrick.contains(&'_') {
                return GuessOutcome::GameOver {
                    win: true,
                    word: word.to_string(),
                    definition: self.definition.clone()
                };
            }
            return GuessOutcome::LetterHit {
                letter: c,
                remaining_guesses: self.remain
            };
        } 

        self.wrong.push(c);
        self.remain = self.remain.saturating_sub(1);

        if self.remain > 0 {
            return GuessOutcome::LetterMiss {
                letter: c,
                remaining_guesses: self.remain
            };
        }
        return GuessOutcome::GameOver {
            win: false,
            word: word.to_string(),
            definition: self.definition.clone()
        }

    }

    fn handle_word_guess(&mut self, guess: &str, word: &str) -> GuessOutcome{
        let g = guess;

        if g == word {
            self.rubrick = word.chars().collect();
            return GuessOutcome::GameOver {
                win: true,
                word: word.to_string(),
                definition: self.definition.clone()
            };
        }
        self.remain = self.remain.saturating_sub(1);
        if self.remain > 0 {
            return GuessOutcome::FullWordMiss {
                guess: g.to_string(),
                remaining_guesses: self.remain
            };
        }

        return GuessOutcome::GameOver {
            win: false,
            word: word.to_string(),
            definition: self.definition.clone()
        };
    }

    pub fn get_state(&self) -> GameState {
        GameState {
            running: self.running,
            word_length: self.word.as_ref().map_or(0, |w| w.chars().count()),
            rubrick: self.rubrick.iter().collect(),
            wrong: self.wrong.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "),
            remain: self.remain,
            definition: if !self.running { self.definition.clone() } else { None },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_start_game_initialization_and_masking() {
        let mut engine = HangmanEngine::new(6);
        engine.start_game("Cyberpunk 2077!".to_string(), "A game".to_string());

        let state = engine.get_state();
        assert!(state.running);
        assert_eq!(state.rubrick, "_________ 2077!");
        assert_eq!(state.remain, 6);
        assert!(state.wrong.is_empty());
        assert_eq!(state.definition, None);
    }

    #[test]
    fn test_start_game_resets_previous_run_state() {
        let mut engine = HangmanEngine::new(6);
        
        // Run 1: burn some lives and set tried letters
        engine.start_game("first".to_string(), "def1".to_string());
        engine.process_guess("z");
        engine.process_guess("x");

        // Run 2: start a new game on the same instance
        engine.start_game("second".to_string(), "def2".to_string());
        
        let state = engine.get_state();
        assert_eq!(state.rubrick, "______");
        assert_eq!(state.remain, 6);
        assert!(state.wrong.is_empty());
    }

    fn setup_engine() -> HangmanEngine {
        let mut engine = HangmanEngine::new(3);
        engine.start_game("rust 2026".to_string(), "Language".to_string());
        engine
    }

    #[test]
    fn test_process_guess_routing_single_letter() {
        let mut engine = setup_engine();

        // Hit
        let outcome = engine.process_guess("r");
        assert!(matches!(outcome, GuessOutcome::LetterHit { letter: 'r', remaining_guesses: 3 }));
        assert_eq!(engine.get_state().rubrick, "r___ 2026");

        // Miss
        let outcome = engine.process_guess("z");
        assert!(matches!(outcome, GuessOutcome::LetterMiss { letter: 'z', remaining_guesses: 2 }));
        assert_eq!(engine.get_state().remain, 2);
    }

    #[test]
    fn test_process_guess_single_letter_win() {
        let mut engine = setup_engine();

        let outcome = engine.process_guess("r");
        assert!(matches!(outcome, GuessOutcome::LetterHit { letter: 'r', remaining_guesses: 3 }));
        assert_eq!(engine.get_state().rubrick, "r___ 2026");
        let outcome = engine.process_guess("u");
        assert!(matches!(outcome, GuessOutcome::LetterHit { letter: 'u', remaining_guesses: 3 }));
        assert_eq!(engine.get_state().rubrick, "ru__ 2026");
        let outcome = engine.process_guess("s");
        assert!(matches!(outcome, GuessOutcome::LetterHit { letter: 's', remaining_guesses: 3 }));
        assert_eq!(engine.get_state().rubrick, "rus_ 2026");
        let outcome = engine.process_guess("t");
        assert!(matches!(outcome, GuessOutcome::GameOver { win: true, ..}));
        assert_eq!(engine.get_state().rubrick, "rust 2026");
        
    }

    #[test]
    fn test_process_guess_routing_full_word() {
        let mut engine = setup_engine();

        // Full word miss
        let outcome = engine.process_guess("rust 2025");
        assert!(matches!(outcome, GuessOutcome::FullWordMiss { remaining_guesses: 2, .. }));

        // Full word hit (Win trigger)
        let outcome = engine.process_guess("rust 2026");
        assert!(matches!(outcome, GuessOutcome::GameOver { win: true, .. }));
        assert_eq!(engine.get_state().rubrick, "rust 2026");
    }

    #[test]
    fn test_process_guess_input_guards() {
        let mut engine = setup_engine();

        // Non-alphabetic character ignored
        assert!(matches!(engine.process_guess("1"), GuessOutcome::Ignored));
        
        // Invalid length ignored
        assert!(matches!(engine.process_guess("invalidlength"), GuessOutcome::Ignored));

        // Duplicate guess detected
        engine.process_guess("r");
        assert!(matches!(engine.process_guess("r"), GuessOutcome::AlreadyGuessed('r')));

        // Lives remain unpenalized by guarded inputs
        assert_eq!(engine.get_state().remain, 3);
    }

    #[test]
    fn test_process_guess_loss_condition() {
        let mut engine = HangmanEngine::new(2);
        engine.start_game("ox".to_string(), "A bovine animal.".to_string());

        // Miss 1
        let outcome = engine.process_guess("a");
        assert!(matches!(outcome, GuessOutcome::LetterMiss { remaining_guesses: 1, .. }));

        // Miss 2 (Terminal loss)
        let outcome = engine.process_guess("b");
        match outcome {
            GuessOutcome::GameOver { win, word, definition } => {
                assert!(!win);
                assert_eq!(word, "ox");
                assert_eq!(definition, Some("A bovine animal.".to_string()));
            }
            _ => panic!("Expected GameOver loss variant"),
        }

        let state = engine.get_state();
        assert!(!state.running);
        assert_eq!(state.definition, Some("A bovine animal.".to_string()));
    }

    #[test]
    fn test_process_guess_ignored_when_not_running() {
        let mut engine = HangmanEngine::new(1);
        engine.start_game("a".to_string(), "def".to_string());

        // Win the game
        engine.process_guess("a");
        assert!(!engine.get_state().running);

        // Attempt guess after game over
        let outcome = engine.process_guess("b");
        assert!(matches!(outcome, GuessOutcome::Ignored));
    }
}