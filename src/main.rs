mod games;

use games::read_line;

fn main() {
    println!("Welcome to the world of terminal games powered by Rust!");

    loop {
        print_menu();
        let choice = read_line("Enter the number of your choice: ");

        match choice.as_str() {
            "1" => games::rps::run(),
            "2" => games::twenty_forty_eight::run(),
            "3" => games::tic_tac_toe::run(),
            "4" => games::guess_number::run(),
            "5" => games::hangman::run(),
            "0" | "q" | "quit" | "exit" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, please try again.\n"),
        }
    }
}

fn print_menu() {
    println!("\nChoose your game:");
    println!("1. Rock Paper Scissors");
    println!("2. 2048");
    println!("3. Tic-Tac-Toe");
    println!("4. Number Guessing Game");
    println!("5. Hangman");
    println!("0. Quit");
}
