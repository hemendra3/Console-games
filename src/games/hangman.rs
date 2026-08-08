use super::{read_line, read_yes_no};
use rand::Rng;
use std::collections::HashSet;

const WORDS: &[&str] = &[
    "rust", "compiler", "keyboard", "terminal", "function",
    "variable", "iterator", "borrow", "crate", "closure",
];

const MAX_WRONG_GUESSES: u32 = 6;

const STAGES: [&str; MAX_WRONG_GUESSES as usize + 1] = [
    "
  +---+
      |
      |
      |
     ===",
    "
  +---+
  O   |
      |
      |
     ===",
    "
  +---+
  O   |
  |   |
      |
     ===",
    "
  +---+
  O   |
 /|   |
      |
     ===",
    "
  +---+
  O   |
 /|\\  |
      |
     ===",
    "
  +---+
  O   |
 /|\\  |
 /    |
     ===",
    "
  +---+
  O   |
 /|\\  |
 / \\  |
     ===",
];

/// Runs a full Hangman session until the player declines a rematch.
pub fn run() {
    println!("Welcome to Hangman!");
    loop {
        play_round();
        if !read_yes_no("\nPlay again? (yes/no): ") {
            break;
        }
    }
    println!("Thanks for playing!");
}

fn play_round() {
    let word = WORDS[rand::rng().random_range(0..WORDS.len())];
    let letters: HashSet<char> = word.chars().collect();
    let mut guessed: HashSet<char> = HashSet::new();
    let mut wrong_guesses = 0;

    loop {
        println!("{}", STAGES[wrong_guesses as usize]);
        print_progress(word, &guessed);
        println!(
            "Wrong guesses: {wrong_guesses}/{MAX_WRONG_GUESSES}   Guessed letters: {}",
            sorted_guessed(&guessed)
        );

        if letters.is_subset(&guessed) {
            println!("\x1b[32mYou guessed it — the word was \"{word}\"!\x1b[0m");
            return;
        }
        if wrong_guesses >= MAX_WRONG_GUESSES {
            println!("{}", STAGES[MAX_WRONG_GUESSES as usize]);
            println!("\x1b[31mOut of guesses! The word was \"{word}\".\x1b[0m");
            return;
        }

        let input = read_line("Guess a letter: ").to_lowercase();
        let letter = match input.chars().next() {
            Some(c) if input.chars().count() == 1 && c.is_ascii_alphabetic() => c,
            _ => {
                println!("Please enter a single letter.");
                continue;
            }
        };

        if guessed.contains(&letter) {
            println!("You already guessed '{letter}'.");
            continue;
        }
        guessed.insert(letter);
        if !letters.contains(&letter) {
            wrong_guesses += 1;
        }
    }
}

fn print_progress(word: &str, guessed: &HashSet<char>) {
    let display: String = word
        .chars()
        .map(|c| if guessed.contains(&c) { c } else { '_' })
        .map(|c| format!("{c} "))
        .collect();
    println!("{}", display.trim_end());
}

fn sorted_guessed(guessed: &HashSet<char>) -> String {
    let mut letters: Vec<char> = guessed.iter().copied().collect();
    letters.sort_unstable();
    letters.into_iter().collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_reveals_only_guessed_letters() {
        let guessed: HashSet<char> = ['r', 's'].into_iter().collect();
        let word = "rust";
        let masked: String = word
            .chars()
            .map(|c| if guessed.contains(&c) { c } else { '_' })
            .collect();
        assert_eq!(masked, "r_s_");
    }

    #[test]
    fn all_letters_guessed_means_word_solved() {
        let word = "cat";
        let letters: HashSet<char> = word.chars().collect();
        let guessed: HashSet<char> = ['c', 'a', 't'].into_iter().collect();
        assert!(letters.is_subset(&guessed));
    }
}
