use rand::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Board(pub [[u16; 4]; 4]);

impl Board {
    pub fn new() -> Self {
        Board([[0; 4]; 4])
    }

    pub fn clear(&mut self) {
        self.0 = [[0; 4]; 4];
    }

    pub fn initialize(&mut self, rng: &mut ThreadRng) {
        self.spawn_tile(rng);
        self.spawn_tile(rng);
    }

    pub fn is_game_over(&self) -> bool {
        let b = &self.0;
        // Any empty cell
        if b.iter().any(|row| row.iter().any(|&x| x == 0)) {
            return false;
        }
        // Any mergeable horizontal
        for row in b {
            for i in 0..3 {
                if row[i] == row[i + 1] {
                    return false;
                }
            }
        }
        // Any mergeable vertical
        for c in 0..4 {
            for r in 0..3 {
                if b[r][c] == b[r + 1][c] {
                    return false;
                }
            }
        }
        true
    }

    pub fn spawn_tile(&mut self, rng: &mut ThreadRng) {
        let mut empty = Vec::new();
        for r in 0..4 {
            for c in 0..4 {
                if self.0[r][c] == 0 {
                    empty.push((r, c));
                }
            }
        }
        if empty.is_empty() {
            return;
        }
        let &(r, c) = empty.choose(rng).unwrap();
        self.0[r][c] = if rng.gen::<f32>() < 0.9 { 2 } else { 4 };
    }

    pub fn move_left(&mut self) -> bool {
        let mut moved = false;
        for row in &mut self.0 {
            let (new_row, did_move) = merge_row(row.iter().copied());
            if did_move {
                moved = true;
            }
            *row = new_row;
        }
        moved
    }

    pub fn move_right(&mut self) -> bool {
        let mut moved = false;
        for row in &mut self.0 {
            let (new_row, did_move) = merge_row(row.iter().rev().copied());
            let mut reversed = new_row;
            reversed.reverse();
            if did_move {
                moved = true;
            }
            *row = reversed;
        }
        moved
    }

    pub fn move_up(&mut self) -> bool {
        let mut moved = false;
        for col in 0..4 {
            let col_vals: Vec<u16> = (0..4).map(|row| self.0[row][col]).collect();
            let (merged, did_move) = merge_row(col_vals.into_iter());
            if did_move {
                moved = true;
            }
            for row in 0..4 {
                self.0[row][col] = merged[row];
            }
        }
        moved
    }

    pub fn move_down(&mut self) -> bool {
        let mut moved = false;
        for col in 0..4 {
            let col_vals: Vec<u16> = (0..4).rev().map(|row| self.0[row][col]).collect();
            let (merged, did_move) = merge_row(col_vals.into_iter());
            let mut reversed = merged;
            reversed.reverse();
            if did_move {
                moved = true;
            }
            for row in 0..4 {
                self.0[row][col] = reversed[row];
            }
        }
        moved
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
