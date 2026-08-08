use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::style::{Color, ResetColor, SetForegroundColor};
use crossterm::terminal::ClearType;
use crossterm::{cursor, execute, queue, terminal};
use rand::Rng;
use std::io::{self, Write};

const SIZE: usize = 4;
type Board = [[u32; SIZE]; SIZE];

enum Outcome {
    Won,
    Lost,
    Quit,
}

/// Runs a full 2048 session using raw-mode arrow-key input. Enters an
/// alternate screen so the player's normal terminal scrollback is untouched.
pub fn run() {
    let mut board: Board = [[0; SIZE]; SIZE];
    spawn_tile(&mut board);
    spawn_tile(&mut board);

    if terminal::enable_raw_mode().is_err() {
        println!("This terminal doesn't support raw mode, so 2048 can't run here.");
        return;
    }
    let mut out = io::stdout();
    execute!(out, terminal::EnterAlternateScreen, cursor::Hide).ok();

    let outcome = game_loop(&mut board, &mut out);

    execute!(out, terminal::LeaveAlternateScreen, cursor::Show).ok();
    terminal::disable_raw_mode().ok();

    match outcome {
        Outcome::Won => println!("You reached 2048! You win!"),
        Outcome::Lost => println!("No more moves left. Game over!"),
        Outcome::Quit => println!("Thanks for playing 2048!"),
    }
}

fn game_loop(board: &mut Board, out: &mut impl Write) -> Outcome {
    let mut won_already = false;
    loop {
        render(board, out, won_already);

        if !won_already && has_won(board) {
            won_already = true;
        }
        if is_game_over(board) {
            return if won_already { Outcome::Won } else { Outcome::Lost };
        }

        let key = match event::read() {
            Ok(Event::Key(k)) if k.kind == KeyEventKind::Press => k.code,
            Ok(_) => continue,
            Err(_) => return Outcome::Quit,
        };

        let moved = match key {
            KeyCode::Up | KeyCode::Char('w') => move_up(board),
            KeyCode::Down | KeyCode::Char('s') => move_down(board),
            KeyCode::Left | KeyCode::Char('a') => move_left(board),
            KeyCode::Right | KeyCode::Char('d') => move_right(board),
            KeyCode::Char('q') | KeyCode::Esc => return Outcome::Quit,
            _ => false,
        };

        if moved {
            spawn_tile(board);
        }
    }
}

fn render(board: &Board, out: &mut impl Write, won_already: bool) {
    queue!(out, terminal::Clear(ClearType::All), cursor::MoveTo(0, 0)).ok();
    writeln!(out, "2048 — arrow keys / WASD to move, Q to quit\r").ok();
    if won_already {
        writeln!(out, "(You've already won — keep going for a higher score!)\r").ok();
    }
    writeln!(out, "\r").ok();

    for _ in board {
        write!(out, "+------").ok();
    }
    writeln!(out, "+\r").ok();

    for row in board {
        for &cell in row {
            write!(out, "|").ok();
            if cell == 0 {
                write!(out, "      ").ok();
            } else {
                let color = tile_color(cell);
                queue!(out, SetForegroundColor(color)).ok();
                write!(out, "{cell:^6}").ok();
                queue!(out, ResetColor).ok();
            }
        }
        writeln!(out, "|\r").ok();
        for _ in board {
            write!(out, "+------").ok();
        }
        writeln!(out, "+\r").ok();
    }
    out.flush().ok();
}

fn tile_color(value: u32) -> Color {
    match value {
        2 | 4 => Color::White,
        8 | 16 => Color::Yellow,
        32 | 64 => Color::Red,
        128 | 256 | 512 => Color::Green,
        _ => Color::Magenta,
    }
}

fn spawn_tile(board: &mut Board) {
    let empty: Vec<(usize, usize)> = (0..SIZE)
        .flat_map(|r| (0..SIZE).map(move |c| (r, c)))
        .filter(|&(r, c)| board[r][c] == 0)
        .collect();

    if empty.is_empty() {
        return;
    }
    let (r, c) = empty[rand::rng().random_range(0..empty.len())];
    board[r][c] = if rand::rng().random_range(0..10) == 0 { 4 } else { 2 };
}

/// Slides and merges a single row to the left, returning whether it changed.
fn slide_row_left(row: &mut [u32; SIZE]) -> bool {
    let original = *row;
    let mut values: Vec<u32> = row.iter().copied().filter(|&v| v != 0).collect();

    let mut merged = Vec::with_capacity(SIZE);
    let mut i = 0;
    while i < values.len() {
        if i + 1 < values.len() && values[i] == values[i + 1] {
            merged.push(values[i] * 2);
            i += 2;
        } else {
            merged.push(values[i]);
            i += 1;
        }
    }
    values = merged;
    values.resize(SIZE, 0);
    row.copy_from_slice(&values);
    *row != original
}

fn move_left(board: &mut Board) -> bool {
    let mut changed = false;
    for row in board.iter_mut() {
        changed |= slide_row_left(row);
    }
    changed
}

fn move_right(board: &mut Board) -> bool {
    let mut changed = false;
    for row in board.iter_mut() {
        row.reverse();
        changed |= slide_row_left(row);
        row.reverse();
    }
    changed
}

fn transpose(board: &Board) -> Board {
    let mut t: Board = [[0; SIZE]; SIZE];
    for r in 0..SIZE {
        for c in 0..SIZE {
            t[c][r] = board[r][c];
        }
    }
    t
}

fn move_up(board: &mut Board) -> bool {
    let mut t = transpose(board);
    let changed = move_left(&mut t);
    *board = transpose(&t);
    changed
}

fn move_down(board: &mut Board) -> bool {
    let mut t = transpose(board);
    let changed = move_right(&mut t);
    *board = transpose(&t);
    changed
}

fn has_won(board: &Board) -> bool {
    board.iter().flatten().any(|&v| v >= 2048)
}

fn is_game_over(board: &Board) -> bool {
    if board.iter().flatten().any(|&v| v == 0) {
        return false;
    }
    for r in 0..SIZE {
        for c in 0..SIZE {
            let v = board[r][c];
            if c + 1 < SIZE && board[r][c + 1] == v {
                return false;
            }
            if r + 1 < SIZE && board[r + 1][c] == v {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_merges_adjacent_equal_tiles_once() {
        let mut row = [2, 2, 2, 0];
        assert!(slide_row_left(&mut row));
        assert_eq!(row, [4, 2, 0, 0]);
    }

    #[test]
    fn slide_compacts_without_merging_distinct_tiles() {
        let mut row = [0, 2, 0, 4];
        assert!(slide_row_left(&mut row));
        assert_eq!(row, [2, 4, 0, 0]);
    }

    #[test]
    fn slide_reports_no_change_when_already_settled() {
        let mut row = [2, 4, 8, 16];
        assert!(!slide_row_left(&mut row));
    }

    #[test]
    fn move_up_merges_columns() {
        let mut board: Board = [[0; SIZE]; SIZE];
        board[0][0] = 2;
        board[1][0] = 2;
        assert!(move_up(&mut board));
        assert_eq!(board[0][0], 4);
        assert_eq!(board[1][0], 0);
    }

    #[test]
    fn detects_win_and_game_over() {
        let mut board: Board = [[2; SIZE]; SIZE];
        assert!(!has_won(&board));
        board[0][0] = 2048;
        assert!(has_won(&board));

        let full_no_moves: Board = [
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ];
        assert!(is_game_over(&full_no_moves));
    }
}
