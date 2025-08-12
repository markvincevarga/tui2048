use std::io::{self, Write};
use std::process::exit;
use std::time::Duration;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    terminal::{self, ClearType},
};
use rand::prelude::*;

struct Game {
    board: [[u16; 4]; 4],
    running: bool,
    rng: ThreadRng,
}

impl Game {
    fn new() -> Self {
        let mut game = Self {
            board: [[0; 4]; 4],
            running: true,
            rng: rand::thread_rng(),
        };
        game.spawn_tile();
        game.spawn_tile();
        game
    }

    fn draw(&self) -> std::io::Result<()> {
        let mut stdout = io::stdout();
        queue!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;
        let board_top = 0;
        let row_count = self.board.len();
        let sep = "+----+----+----+----+\n";
        queue!(stdout, cursor::MoveTo(0, board_top))?;
        write!(stdout, "{}", sep)?;
        for (y, row) in self.board.iter().enumerate() {
            // Print row
            queue!(
                stdout,
                cursor::MoveTo(0, board_top as u16 + 1 + y as u16 * 2)
            )?;
            write!(stdout, "|")?;
            for &cell in row {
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
        if self.is_game_over() {
            writeln!(stdout, "Game Over! Press 'q' to quit.")?;
        } else {
            writeln!(
                stdout,
                "Use arrow keys to move. Press 'q' or Ctrl+C to quit."
            )?;
        }
        stdout.flush()?;
        Ok(())
    }

    fn handle_input(&mut self, key: KeyEvent) {
        if self.is_game_over() {
            if let KeyCode::Char('q') = key.code {
                self.running = false;
            }
            return;
        }
        let before = self.board;
        match key.code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Left => {
                self.move_left();
            }
            KeyCode::Right => {
                self.move_right();
            }
            KeyCode::Up => {
                self.move_up();
            }
            KeyCode::Down => {
                self.move_down();
            }
            _ => {}
        }
        if self.board != before {
            self.spawn_tile();
        }
    }

    fn move_left(&mut self) {
        for row in &mut self.board {
            let (new_row, _) = Self::merge_row(row.iter().copied());
            *row = new_row;
        }
    }

    fn move_right(&mut self) {
        for row in &mut self.board {
            let (new_row, _) = Self::merge_row(row.iter().rev().copied());
            let mut reversed = new_row;
            reversed.reverse();
            *row = reversed;
        }
    }

    fn move_up(&mut self) {
        for col in 0..4 {
            let col_vals: Vec<u16> = (0..4).map(|row| self.board[row][col]).collect();
            let (merged, _) = Self::merge_row(col_vals.into_iter());
            for row in 0..4 {
                self.board[row][col] = merged[row];
            }
        }
    }

    fn move_down(&mut self) {
        for col in 0..4 {
            let col_vals: Vec<u16> = (0..4).rev().map(|row| self.board[row][col]).collect();
            let (merged, _) = Self::merge_row(col_vals.into_iter());
            let mut reversed = merged;
            reversed.reverse();
            for row in 0..4 {
                self.board[row][col] = reversed[row];
            }
        }
    }

    fn merge_row<I: Iterator<Item = u16>>(iter: I) -> ([u16; 4], bool) {
        let tiles: Vec<u16> = iter.filter(|&x| x != 0).collect();
        let mut merged = [0u16; 4];
        let mut i = 0;
        let mut moved = false;
        let mut skip = false;
        let len = tiles.len();
        let mut idx = 0;
        while i < len {
            if skip {
                skip = false;
                i += 1;
                continue;
            }
            if i + 1 < len && tiles[i] == tiles[i + 1] {
                merged[idx] = tiles[i] * 2;
                skip = true;
                moved = true;
            } else {
                merged[idx] = tiles[i];
                if tiles[i] != 0 && idx != i {
                    moved = true;
                }
            }
            idx += 1;
            i += 1;
        }
        (merged, moved)
    }

    fn spawn_tile(&mut self) {
        let mut empty = Vec::new();
        for r in 0..4 {
            for c in 0..4 {
                if self.board[r][c] == 0 {
                    empty.push((r, c));
                }
            }
        }
        if empty.is_empty() {
            return;
        }
        let &(r, c) = empty.choose(&mut self.rng).unwrap();
        self.board[r][c] = if self.rng.gen::<f32>() < 0.9 { 2 } else { 4 };
    }

    fn is_game_over(&self) -> bool {
        // Any empty cell
        if self.board.iter().any(|row| row.iter().any(|&x| x == 0)) {
            return false;
        }
        // Any mergeable horizontal
        for row in &self.board {
            for i in 0..3 {
                if row[i] == row[i + 1] {
                    return false;
                }
            }
        }
        // Any mergeable vertical
        for c in 0..4 {
            for r in 0..3 {
                if self.board[r][c] == self.board[r + 1][c] {
                    return false;
                }
            }
        }
        true
    }
}

fn main() -> std::io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    let mut game = Game::new();

    game.draw()?;

    'mainloop: loop {
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL)
                    {
                        break 'mainloop;
                    }
                    game.handle_input(key);
                    if !game.running {
                        break 'mainloop;
                    }
                    game.draw()?;
                }
                _ => {}
            }
        }
    }

    execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
    terminal::disable_raw_mode()?;
    println!("Goodbye!");
    exit(0);
}
