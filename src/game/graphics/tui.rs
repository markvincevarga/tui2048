use crate::game::logic::Board;
use std::io::{self, Write};

use crossterm::{
    cursor, queue,
    terminal::{self, ClearType},
};

pub fn draw(board: &Board, save_path: &Option<String>) -> std::io::Result<()> {
    let mut stdout = io::stdout();
    queue!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )?;
    let board_top = 0;
    let row_count = 4;
    let sep = "+----+----+----+----+\n";
    queue!(stdout, cursor::MoveTo(0, board_top))?;
    write!(stdout, "{}", sep)?;
    for y in 0..4 {
        queue!(
            stdout,
            cursor::MoveTo(0, board_top as u16 + 1 + y as u16 * 2)
        )?;
        write!(stdout, "|")?;
        for &cell in &board.0[y] {
            if cell == 0 {
                write!(stdout, "    |")?;
            } else {
                write!(stdout, "{:^4}|", cell)?;
            }
        }
        writeln!(stdout)?;
        queue!(
            stdout,
            cursor::MoveTo(0, board_top as u16 + 2 + y as u16 * 2)
        )?;
        write!(stdout, "{}", sep)?;
    }
    let help_line = (row_count * 2 + 2) as u16;
    queue!(stdout, cursor::MoveTo(0, help_line))?;
    if board.is_game_over() {
        writeln!(stdout, "Game Over! Press 'q' to quit.")?;
    } else if let Some(ref path) = save_path {
        writeln!(stdout, "Use arrows to move. 'q'=quit.")?;
        queue!(stdout, cursor::MoveTo(0, help_line + 1))?;
        writeln!(stdout, "Autosaving to: {}", path)?;
    } else {
        writeln!(stdout, "Use arrows to move. 'q'=quit.")?;
        queue!(stdout, cursor::MoveTo(0, help_line + 1))?;
        writeln!(
            stdout,
            "To enable autosave, set the environment variable R2048_SAVE_PATH to a file path."
        )?;
    }
    stdout.flush()?;
    Ok(())
}
