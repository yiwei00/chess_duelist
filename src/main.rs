mod board;
mod game;
mod moves;
// lookup table is generated via script, skip when formatting
#[rustfmt::skip]
mod lookup_tables;

use game::GameState;

fn main() {
    let game_state = GameState::new();
    println!("{:?}", game_state);
}
