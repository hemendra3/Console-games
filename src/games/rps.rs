use super::{read_line, read_yes_no};
use rand::Rng;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Move {
    Rock,
    Paper,
    Scissors,
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Outcome {
    Win,
    Lose,
    Draw,
}

impl Move {
    fn from_str(input: &str) -> Option<Move> {
        match input.trim().to_lowercase().as_str() {
            "rock" | "r" => Some(Move::Rock),
            "paper" | "p" => Some(Move::Paper),
            "scissors" | "s" => Some(Move::Scissors),
            _ => None,
        }
    }

    fn random() -> Move {
        match rand::rng().random_range(0..3) {
            0 => Move::Rock,
            1 => Move::Paper,
            _ => Move::Scissors,
        }
    }

    fn play(self, other: Move) -> Outcome {
        use Move::*;
        match (self, other) {
            (a, b) if a == b => Outcome::Draw,
            (Rock, Scissors) | (Paper, Rock) | (Scissors, Paper) => Outcome::Win,
            _ => Outcome::Lose,
        }
    }
}

/// Runs a full Rock/Paper/Scissors session: repeated rounds with a running
/// score, until the player declines to play again.
pub fn run() {
    println!("Welcome to Rock Paper Scissors!");
    let mut user_score = 0;
    let mut computer_score = 0;

    loop {
        println!("\nCurrent Score: You {user_score} - {computer_score} Computer");
        let input = read_line("Enter Rock, Paper, or Scissors (or R/P/S): ");

        let user_move = match Move::from_str(&input) {
            Some(m) => m,
            None => {
                println!("Invalid input, please try again.");
                continue;
            }
        };

        let computer_move = Move::random();

        println!("You played:     {:?}", user_move);
        println!("Computer played {:?}", computer_move);

        let result = user_move.play(computer_move);

        match result {
            Outcome::Win => {
                user_score += 1;
                println!("\x1b[32mYou Win!\x1b[0m");
            }
            Outcome::Lose => {
                computer_score += 1;
                println!("\x1b[31mYou Lose!\x1b[0m");
            }
            Outcome::Draw => println!("\x1b[33mIt's a Draw!\x1b[0m"),
        }

        if !read_yes_no("\nDo you want to play again? (yes/no): ") {
            break;
        }
    }

    println!(
        "\nFinal Score: You {user_score} - {computer_score} Computer. Thanks for playing!"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_words_and_letters() {
        assert_eq!(Move::from_str("rock"), Some(Move::Rock));
        assert_eq!(Move::from_str("R"), Some(Move::Rock));
        assert_eq!(Move::from_str("paper"), Some(Move::Paper));
        assert_eq!(Move::from_str("s"), Some(Move::Scissors));
        assert_eq!(Move::from_str("lizard"), None);
    }

    #[test]
    fn same_move_is_a_draw() {
        assert_eq!(Move::Rock.play(Move::Rock), Outcome::Draw);
    }

    #[test]
    fn rock_beats_scissors_and_loses_to_paper() {
        assert_eq!(Move::Rock.play(Move::Scissors), Outcome::Win);
        assert_eq!(Move::Rock.play(Move::Paper), Outcome::Lose);
    }
}
