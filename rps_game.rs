use rand::Rng;
use std::io;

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

pub fn rps_game_update() ->bool {
    println!("Welcome to Rock Paper Scissors!");
    let mut user_score = 0;
    let mut computer_score = 0;

    println!("\nCurrent Score: You {user_score} - {computer_score} Computer");
    println!("Enter Rock, Paper, or Scissors (or R/P/S):");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let user_move = match Move::from_str(&input) {
        Some(m) => m,
        None => {
            println!("Invalid input!");
            return false;
        }
    };

    let computer_move = Move::random();

    println!("You played:     {:?}", user_move);
    println!("Computer played {:?}", computer_move);

    let result = user_move.play(computer_move);

    if result == Outcome::Win {
        user_score += 1;
    } else if result == Outcome::Lose {
        computer_score += 1;
    }

    match result {
        Outcome::Win => println!("\x1b[32mYou Win!\x1b[0m"),     // Green
        Outcome::Lose => println!("\x1b[31mYou Lose!\x1b[0m"),   // Red
        Outcome::Draw => println!("\x1b[33mIt's a Draw!\x1b[0m"), // Yellow
    }
    println!("\nCurrent Score: You {user_score} - {computer_score} Computer");
        let play_again = loop {
        println!("Do you want to play again? (yes/no)");
        let mut response = String::new();
        io::stdin().read_line(&mut response).unwrap();
        match response.trim().to_lowercase().as_str() {
            "yes" | "y" => break true,
            "no" | "n" => break false,
            _ => println!("Please answer with 'yes' or 'no'. (or 'y'/'n')"),
        };
    };
    play_again
}
