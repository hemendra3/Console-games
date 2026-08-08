use super::{read_line, read_yes_no};
use rand::Rng;

const MIN: u32 = 1;
const MAX: u32 = 100;

/// Runs a full Number Guessing session until the player declines a rematch.
pub fn run() {
    println!("Welcome to the Number Guessing Game!");
    loop {
        play_round();
        if !read_yes_no("\nPlay again? (yes/no): ") {
            break;
        }
    }
    println!("Thanks for playing!");
}

fn play_round() {
    let target = rand::rng().random_range(MIN..=MAX);
    println!("\nI'm thinking of a number between {MIN} and {MAX}.");

    let mut attempts = 0;
    loop {
        let input = read_line("Your guess: ");
        let guess: u32 = match input.parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Please enter a whole number.");
                continue;
            }
        };
        attempts += 1;

        match guess.cmp(&target) {
            std::cmp::Ordering::Less => println!("Higher!"),
            std::cmp::Ordering::Greater => println!("Lower!"),
            std::cmp::Ordering::Equal => {
                let word = if attempts == 1 { "guess" } else { "guesses" };
                println!("\x1b[32mCorrect! You got it in {attempts} {word}.\x1b[0m");
                break;
            }
        }
    }
}
