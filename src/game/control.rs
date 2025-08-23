use crate::game::logic::Board;
use crossterm::event::{KeyCode, KeyEvent};

pub struct GameInputResult {
    pub quit: bool,
    pub board_changed: bool,
}

pub fn handle_game_input(
    board: &mut Board,
    key: KeyEvent,
    rng: &mut rand::rngs::ThreadRng,
) -> GameInputResult {
    let before = board.0;
    match key.code {
        KeyCode::Char('q') => {
            return GameInputResult {
                quit: true,
                board_changed: false,
            }
        }
        KeyCode::Char('c')
            if key
                .modifiers
                .contains(crossterm::event::KeyModifiers::CONTROL) =>
        {
            return GameInputResult {
                quit: true,
                board_changed: false,
            };
        }
        KeyCode::Char('n') if board.is_game_over() => {
            board.clear();
            board.initialize(rng);
            return GameInputResult {
                quit: false,
                board_changed: true,
            };
        }
        KeyCode::Left if !board.is_game_over() => {
            board.move_left();
        }
        KeyCode::Right if !board.is_game_over() => {
            board.move_right();
        }
        KeyCode::Up if !board.is_game_over() => {
            board.move_up();
        }
        KeyCode::Down if !board.is_game_over() => {
            board.move_down();
        }
        _ => {}
    }
    let mut moved = false;
    if board.0 != before {
        board.spawn_tile(rng);
        moved = true;
    }
    GameInputResult {
        quit: false,
        board_changed: moved,
    }
}
