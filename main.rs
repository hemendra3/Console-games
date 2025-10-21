mod rps_game;
use rps_game::rps_game_update;


fn main() {
    println!("Welcome to the world of terminal games powered by Rust!");
    println!("Choose your game:\n1. Rock Paper Scissors");
    println!("Enter the number of your choice:");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let choice: u32 = input.trim().parse().unwrap_or(0);
    match choice {
        1 => {
            println!("Starting Rock Paper Scissors...");
            let mut play_again = true;
            while play_again {
                play_again = rps_game_update();
            }
        },
        _ => println!("Invalid choice! Please run the program again."),
    }
}
