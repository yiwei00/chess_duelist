mod board;

use board::{GameState, Square};

fn main() {
    let game_state = GameState::new();
    println!("{:?}", game_state);
}
