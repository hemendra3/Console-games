pub mod rps;
pub mod twenty_forty_eight;
pub mod tic_tac_toe;
pub mod guess_number;
pub mod hangman;

use std::io::{self, Write};

/// Prints a prompt without a trailing newline, flushes stdout, then reads a
/// trimmed line of input from the user. Exits the process on EOF (e.g. piped
/// input running out) instead of looping forever on an empty read.
pub fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    let bytes_read = io::stdin().read_line(&mut input).unwrap();
    if bytes_read == 0 {
        println!("\nNo more input, exiting.");
        std::process::exit(0);
    }
    input.trim().to_string()
}

/// Repeatedly prompts until the user answers yes/no, returning true for yes.
pub fn read_yes_no(prompt: &str) -> bool {
    loop {
        let response = read_line(prompt).to_lowercase();
        match response.as_str() {
            "yes" | "y" => return true,
            "no" | "n" => return false,
            _ => println!("Please answer with 'yes' or 'no' (or 'y'/'n')."),
        }
    }
}
