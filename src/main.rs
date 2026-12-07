mod board;
// lookup table is generated via script, skip when formatting
#[rustfmt::skip]
mod lookup_tables;

use board::Position;

fn main() {
    let init_fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let game_state = Position::new();
    for moves in game_state.gen_legal_moves() {
        println!(
            "from: {:?}, to: {:?}, kind: {:?}",
            moves.from(),
            moves.to(),
            moves.kind()
        );
    }
    let new_position_fen = Position::new().to_fen();
    println!("{:?}", game_state);
    println!("{}", new_position_fen == init_fen);
}
