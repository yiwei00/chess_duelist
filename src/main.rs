mod board;
// lookup table is generated via script, skip when formatting
#[rustfmt::skip]
mod lookup_tables;

use board::Position;

fn main() {
    let game_state = Position::new();
    for moves in game_state.gen_legal_moves() {
        println!(
            "from: {:?}, to: {:?}, kind: {:?}",
            moves.from(),
            moves.to(),
            moves.kind()
        );
    }
    println!("{:?}", game_state);
}
