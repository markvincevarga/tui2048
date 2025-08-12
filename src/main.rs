use std::io::{self, Write};
use std::process::exit;
use std::time::Duration;

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    terminal::{self, ClearType},
};

struct Game {
    board: [[u16; 4]; 4],
    running: bool,
}

impl Game {
    fn new() -> Self {
        Self {
            board: [[0; 4]; 4],
            running: true,
        }
    }

    fn draw(&self) -> std::io::Result<()> {
        let mut stdout = io::stdout();
        queue!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )?;
        for (y, row) in self.board.iter().enumerate() {
            queue!(stdout, cursor::MoveTo(0, y as u16))?;
            for &cell in row {
                if cell == 0 {
                    write!(stdout, ".    ")?;
                } else {
                    write!(stdout, "{:<4} ", cell)?;
                }
            }
            writeln!(stdout)?;
        }
        let help_line = self.board.len() as u16 + 1;
        queue!(stdout, cursor::MoveTo(0, help_line))?;
        writeln!(
            stdout,
            "Use arrow keys to move. Press 'q' or Ctrl+C to quit."
        )?;
        stdout.flush()?;
        Ok(())
    }

    fn handle_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Left => self.move_left(),
            KeyCode::Right => self.move_right(),
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            _ => {}
        }
    }

    fn move_left(&mut self) {
        // Placeholder for left move logic
    }

    fn move_right(&mut self) {
        // Placeholder for right move logic
    }

    fn move_up(&mut self) {
        // Placeholder for up move logic
    }

    fn move_down(&mut self) {
        // Placeholder for down move logic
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
