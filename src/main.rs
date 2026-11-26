mod board;
// lookup table is generated via script, skip when formatting
#[rustfmt::skip]
mod lookup_tables;

use board::Board;

fn main() {
    let game_state = Board::new();
    for moves in game_state.gen_pseudo_legal_moves() {
        println!(
            "from: {:?}, to: {:?}, kind: {:?}",
            moves.from(),
            moves.to(),
            moves.kind()
        );
    }
    println!("{:?}", game_state);
}
