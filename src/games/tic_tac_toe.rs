use super::read_line;
use rand::Rng;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Cell {
    Empty,
    X,
    O,
}

const WIN_LINES: [[usize; 3]; 8] = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8], // rows
    [0, 3, 6], [1, 4, 7], [2, 5, 8], // columns
    [0, 4, 8], [2, 4, 6],           // diagonals
];

/// Runs a full Tic-Tac-Toe session (you're X, the computer is O) until the
/// player declines a rematch.
pub fn run() {
    println!("Welcome to Tic-Tac-Toe! You are X, the computer is O.");
    println!("Positions are numbered 1-9, left to right, top to bottom.\n");

    loop {
        play_round();
        if !super::read_yes_no("\nPlay again? (yes/no): ") {
            break;
        }
    }
    println!("Thanks for playing!");
}

fn play_round() {
    let mut board = [Cell::Empty; 9];

    loop {
        print_board(&board);

        let human_move = loop {
            let input = read_line("Your move (1-9): ");
            match input.parse::<usize>() {
                Ok(n) if (1..=9).contains(&n) && board[n - 1] == Cell::Empty => break n - 1,
                Ok(n) if (1..=9).contains(&n) => println!("That spot is taken, try again."),
                _ => println!("Enter a number from 1 to 9."),
            }
        };
        board[human_move] = Cell::X;

        if let Some(winner) = check_winner(&board) {
            print_board(&board);
            announce(winner);
            return;
        }
        if is_full(&board) {
            print_board(&board);
            println!("It's a draw!");
            return;
        }

        let ai_move = choose_ai_move(&board);
        board[ai_move] = Cell::O;

        if let Some(winner) = check_winner(&board) {
            print_board(&board);
            announce(winner);
            return;
        }
        if is_full(&board) {
            print_board(&board);
            println!("It's a draw!");
            return;
        }
    }
}

fn announce(winner: Cell) {
    match winner {
        Cell::X => println!("\x1b[32mYou win!\x1b[0m"),
        Cell::O => println!("\x1b[31mThe computer wins!\x1b[0m"),
        Cell::Empty => unreachable!(),
    }
}

fn print_board(board: &[Cell; 9]) {
    let sym = |c: Cell| match c {
        Cell::Empty => ' ',
        Cell::X => 'X',
        Cell::O => 'O',
    };
    println!();
    for row in 0..3 {
        let cells: Vec<char> = (0..3).map(|col| sym(board[row * 3 + col])).collect();
        println!(" {} | {} | {} ", cells[0], cells[1], cells[2]);
        if row < 2 {
            println!("---+---+---");
        }
    }
    println!();
}

fn check_winner(board: &[Cell; 9]) -> Option<Cell> {
    for line in WIN_LINES {
        let [a, b, c] = line;
        if board[a] != Cell::Empty && board[a] == board[b] && board[b] == board[c] {
            return Some(board[a]);
        }
    }
    None
}

fn is_full(board: &[Cell; 9]) -> bool {
    board.iter().all(|&c| c != Cell::Empty)
}

/// Picks the computer's move: win if possible, else block, else take the
/// center, else a corner, else whatever's left.
fn choose_ai_move(board: &[Cell; 9]) -> usize {
    if let Some(pos) = find_winning_move(board, Cell::O) {
        return pos;
    }
    if let Some(pos) = find_winning_move(board, Cell::X) {
        return pos;
    }
    if board[4] == Cell::Empty {
        return 4;
    }
    let corners = [0, 2, 6, 8];
    let open_corners: Vec<usize> = corners.into_iter().filter(|&i| board[i] == Cell::Empty).collect();
    if !open_corners.is_empty() {
        return open_corners[rand::rng().random_range(0..open_corners.len())];
    }
    let open: Vec<usize> = (0..9).filter(|&i| board[i] == Cell::Empty).collect();
    open[rand::rng().random_range(0..open.len())]
}

fn find_winning_move(board: &[Cell; 9], player: Cell) -> Option<usize> {
    for line in WIN_LINES {
        let cells: Vec<Cell> = line.iter().map(|&i| board[i]).collect();
        let player_count = cells.iter().filter(|&&c| c == player).count();
        let empty_pos = line.iter().find(|&&i| board[i] == Cell::Empty);
        if player_count == 2 {
            if let Some(&pos) = empty_pos {
                return Some(pos);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_row_win() {
        let mut board = [Cell::Empty; 9];
        board[0] = Cell::X;
        board[1] = Cell::X;
        board[2] = Cell::X;
        assert_eq!(check_winner(&board), Some(Cell::X));
    }

    #[test]
    fn no_winner_on_empty_board() {
        let board = [Cell::Empty; 9];
        assert_eq!(check_winner(&board), None);
    }

    #[test]
    fn ai_takes_winning_move_when_available() {
        let mut board = [Cell::Empty; 9];
        board[0] = Cell::O;
        board[1] = Cell::O;
        assert_eq!(choose_ai_move(&board), 2);
    }

    #[test]
    fn ai_blocks_opponent_win() {
        let mut board = [Cell::Empty; 9];
        board[0] = Cell::X;
        board[1] = Cell::X;
        assert_eq!(choose_ai_move(&board), 2);
    }
}
