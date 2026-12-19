use chess_duelist as cd;
use cd::board::Position;
use cd::perft::*;

#[test]
fn test_new_pos_d5() {
    let position = Position::init();
    assert_eq!(perft(&position, 5), 4865609);
}

#[test]
fn test_kiwipete_d4() {
    let position =
        Position::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .unwrap();
    assert_eq!(perft(&position, 4), 4085603);
}
