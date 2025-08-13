use std::env;
use std::io;
use std::process::exit;
use std::time::Duration;

use crossterm::{
    cursor,
    event::{self, Event},
    execute, terminal,
};

mod game;

use game::graphics::tui::draw;
use game::loadsave::{load_state, save_state, GameState};
use game::logic::Board;

fn main() -> std::io::Result<()> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    let save_path = env::var("TUI2048_SAVE_PATH").ok();
    let mut rng = rand::thread_rng();

    let mut board = if let Some(ref path) = save_path {
        if let Some(state) = load_state(path) {
            Board(state.board)
        } else {
            let mut b = Board::new();
            b.initialize(&mut rng);
            save_state(path, &GameState { board: b.0 });
            b
        }
    } else {
        let mut b = Board::new();
        b.initialize(&mut rng);
        b
    };

    draw(&board, &save_path)?;

    'mainloop: loop {
        if event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key) => {
                    if board.is_game_over() {
                        match key.code {
                            crossterm::event::KeyCode::Char('q') => break 'mainloop,
                            crossterm::event::KeyCode::Char('n') => {
                                board = Board::new();
                                board.initialize(&mut rng);
                                draw(&board, &save_path)?;
                                continue;
                            }
                            crossterm::event::KeyCode::Char('c')
                                if key
                                    .modifiers
                                    .contains(crossterm::event::KeyModifiers::CONTROL) =>
                            {
                                break 'mainloop;
                            }
                            _ => {}
                        }
                        draw(&board, &save_path)?;
                        continue;
                    }
                    let result = game::control::handle_game_input(&mut board, key, &mut rng);
                    if result.quit {
                        break 'mainloop;
                    }
                    if result.board_changed {
                        if let Some(ref path) = save_path {
                            save_state(path, &GameState { board: board.0 });
                        }
                    }
                    draw(&board, &save_path)?;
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
