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
    if board.is_game_over() {
        if let KeyCode::Char('q') = key.code {
            return GameInputResult {
                quit: true,
                board_changed: false,
            };
        }
        if key.code == KeyCode::Char('c')
            && key
                .modifiers
                .contains(crossterm::event::KeyModifiers::CONTROL)
        {
            return GameInputResult {
                quit: true,
                board_changed: false,
            };
        }
        return GameInputResult {
            quit: false,
            board_changed: false,
        };
    }
    let before = board.0;
    let mut moved = false;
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
        KeyCode::Left => {
            board.move_left();
        }
        KeyCode::Right => {
            board.move_right();
        }
        KeyCode::Up => {
            board.move_up();
        }
        KeyCode::Down => {
            board.move_down();
        }
        _ => {}
    }
    if board.0 != before {
        board.spawn_tile(rng);
        moved = true;
    }
    GameInputResult {
        quit: false,
        board_changed: moved,
    }
}
