use crate::game::logic::Board;
use std::io::{self, Write};

use crossterm::{
    cursor, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor},
    terminal::{self, ClearType},
};

fn display_help_message(
    stdout: &mut io::Stdout,
    message: &str,
    start_line: u16,
    board_width: usize,
) -> std::io::Result<()> {
    let mut line_offset = 0;
    for raw_line in message.lines() {
        let mut words = raw_line.trim_start().split_whitespace().peekable();
        let mut current_line = String::new();
        while let Some(word) = words.next() {
            if current_line.is_empty() {
                current_line.push_str(word);
            } else if current_line.len() + 1 + word.len() <= board_width {
                current_line.push(' ');
                current_line.push_str(word);
            } else {
                queue!(stdout, cursor::MoveTo(0, start_line + line_offset))?;
                writeln!(stdout, "{}", current_line)?;
                line_offset += 1;
                current_line.clear();
                current_line.push_str(word);
            }
        }
        if !current_line.is_empty() {
            queue!(stdout, cursor::MoveTo(0, start_line + line_offset))?;
            write!(stdout, "{}", current_line)?;
            line_offset += 1;
        }
    }
    Ok(())
}

pub fn draw(board: &Board, save_path: &Option<String>) -> std::io::Result<()> {
    let mut stdout = io::stdout();
    queue!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )?;
    let board_top = 0;
    let row_count = 4;
    let tile_w = 6;
    let tile_h = 3;
    for y in 0..4 {
        queue!(
            stdout,
            cursor::MoveTo(0, board_top as u16 + y as u16 * tile_h)
        )?;
        for &cell in &board.0[y] {
            let (bg, _fg) = tile_colors(cell);
            queue!(
                stdout,
                SetBackgroundColor(bg),
                Print(" ".repeat(tile_w)),
                ResetColor
            )?;
        }
        writeln!(stdout)?;

        queue!(
            stdout,
            cursor::MoveTo(0, board_top as u16 + y as u16 * tile_h + 1)
        )?;
        for &cell in &board.0[y] {
            let (bg, _fg) = tile_colors(cell);
            let num = if cell == 0 {
                " ".repeat(tile_w)
            } else {
                let s = format!("{}", cell);
                let pad = tile_w.saturating_sub(s.len());
                let left = pad / 2;
                let right = pad - left;
                format!("{}{}{}", " ".repeat(left), s, " ".repeat(right))
            };
            queue!(stdout, SetBackgroundColor(bg), Print(num), ResetColor,)?;
        }
        writeln!(stdout)?;

        queue!(
            stdout,
            cursor::MoveTo(0, board_top as u16 + y as u16 * tile_h + 2)
        )?;
        for &cell in &board.0[y] {
            let (bg, _fg) = tile_colors(cell);
            queue!(
                stdout,
                SetBackgroundColor(bg),
                Print(" ".repeat(tile_w)),
                ResetColor
            )?;
        }
        writeln!(stdout)?;
    }
    let help_line = board_top as u16 + (row_count as u16 - 1) * tile_h + 3;
    let board_width = (row_count as usize) * (tile_w as usize);

    if board.is_game_over() {
        let msg = "Game Over! Press 'q' to quit or 'n' for new game.";
        display_help_message(&mut stdout, msg, help_line, board_width)?;
    } else if let Some(ref path) = save_path {
        let msg = format!("Use arrows to move.\n'q'=quit.\nAutosaving to:\n{}", path);
        display_help_message(&mut stdout, &msg, help_line, board_width)?;
    } else {
        let msg = "Use arrows to move.\n'q'=quit.\nTo enable autosave, set the environment variable TUI2048_SAVE_PATH to a file path.";
        display_help_message(&mut stdout, msg, help_line, board_width)?;
    }
    stdout.flush()?;
    Ok(())
}

fn tile_colors(value: u16) -> (Color, Color) {
    match value {
        0 => (
            Color::Rgb {
                r: 204,
                g: 192,
                b: 179,
            },
            Color::Black,
        ),
        2 => (
            Color::Rgb {
                r: 238,
                g: 228,
                b: 218,
            },
            Color::Black,
        ),
        4 => (
            Color::Rgb {
                r: 237,
                g: 224,
                b: 200,
            },
            Color::Black,
        ),
        8 => (
            Color::Rgb {
                r: 242,
                g: 177,
                b: 121,
            },
            Color::Black,
        ),
        16 => (
            Color::Rgb {
                r: 245,
                g: 149,
                b: 99,
            },
            Color::Black,
        ),
        32 => (
            Color::Rgb {
                r: 246,
                g: 124,
                b: 95,
            },
            Color::Black,
        ),
        64 => (
            Color::Rgb {
                r: 246,
                g: 94,
                b: 59,
            },
            Color::Black,
        ),
        128 => (
            Color::Rgb {
                r: 237,
                g: 207,
                b: 114,
            },
            Color::Black,
        ),
        256 => (
            Color::Rgb {
                r: 237,
                g: 204,
                b: 97,
            },
            Color::Black,
        ),
        512 => (
            Color::Rgb {
                r: 237,
                g: 200,
                b: 80,
            },
            Color::Black,
        ),
        1024 => (
            Color::Rgb {
                r: 237,
                g: 197,
                b: 63,
            },
            Color::Black,
        ),
        2048 => (
            Color::Rgb {
                r: 237,
                g: 194,
                b: 46,
            },
            Color::Black,
        ),
        _ => (Color::White, Color::Black),
    }
}
