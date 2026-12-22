use crate::board::*;
use std::sync::OnceLock;

static TEST_POSITIONS: OnceLock<Vec<Position>> = OnceLock::new();

fn test_positions() -> &'static [Position] {
    TEST_POSITIONS.get_or_init(|| {
        vec![
            Position::init(),
            Position::from_fen(
                "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            )
            .unwrap(),
        ]
    })
}

#[test]
fn test_fen_parsing() {
    let minimal = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";
    let with_halfmove = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0";
    let with_fullmove = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    assert!(Position::from_fen(minimal).is_ok());
    assert!(Position::from_fen(with_halfmove).is_ok());
    assert!(Position::from_fen(with_fullmove).is_ok());
}

#[test]
fn test_bad_fen() {
    let empty = "";
    let no_turn = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
    let no_castle = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w";
    let no_ep = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq";
    let bad_str = "abcdefg";

    assert!(Position::from_fen(empty).is_err());
    assert!(Position::from_fen(no_turn).is_err());
    assert!(Position::from_fen(no_castle).is_err());
    assert!(Position::from_fen(no_ep).is_err());

    let bad_board = format!("{} {}", empty, bad_str);
    let bad_turn = format!("{} {}", no_turn, bad_str);
    let bad_castle = format!("{} {}", no_castle, bad_str);
    let bad_ep = format!("{} {}", no_ep, bad_str);
    let bad_halfmove = format!(
        "{} {}",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -", bad_str
    );
    let bad_fullmove = format!(
        "{} {}",
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0", bad_str
    );

    assert!(Position::from_fen(&bad_board).is_err());
    assert!(Position::from_fen(&bad_turn).is_err());
    assert!(Position::from_fen(&bad_castle).is_err());
    assert!(Position::from_fen(&bad_ep).is_err());
    assert!(Position::from_fen(&bad_halfmove).is_err());
    assert!(Position::from_fen(&bad_fullmove).is_err());
}

#[test]
fn test_fen_invertiblity() {
    for position in test_positions() {
        let fen = position.as_fen();
        let from_fen = Position::from_fen(&fen).unwrap();
        assert_eq!(*position, from_fen);
    }
}

#[test]
fn test_make_move_invertibility() {
    for pos in test_positions() {
        for mv in pos.gen_legal_moves() {
            let mut post_move = pos.clone();
            post_move.make_move(mv);
            post_move.unmake_move(mv);
            assert_eq!(*pos, post_move);
        }
    }
}

#[test]
fn test_make_uci_move() {
    for pos in test_positions() {
        for mv in pos.gen_legal_moves() {
            let uci_mv = mv.to_uci();
            let mut post_move = pos.clone();
            let mut post_uci_move = pos.clone();
            post_move.make_move(mv);
            post_uci_move.make_uci_move(&uci_mv).unwrap();
            assert_eq!(post_move, post_uci_move);
        }
    }
}

#[test]
fn test_outcomes() {
    let mut white_mate_in_1 = Position::from_fen("4k3/R7/8/8/8/8/8/1R2K3 w - - 0 1").unwrap();
    white_mate_in_1.make_uci_move("b1b8").unwrap();
    assert_eq!(white_mate_in_1.outcome(), Outcome::CheckmateWhite);

    let mut black_mate_in_1 = Position::from_fen("1r2k3/8/8/8/8/8/r7/4K3 b - - 0 1").unwrap();
    black_mate_in_1.make_uci_move("b8b1").unwrap();
    assert_eq!(black_mate_in_1.outcome(), Outcome::CheckmateBlack);

    let stalemate = Position::from_fen("k7/8/KR6/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(stalemate.outcome(), Outcome::Stalemate);

    let draw_50_moves = Position::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 100 1").unwrap();
    assert_eq!(draw_50_moves.outcome(), Outcome::FiftyMovesDraw);

    let mut threefold = Position::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
    threefold.make_uci_move("a1b1").unwrap();
    threefold.make_uci_move("e8d8").unwrap();
    assert_eq!(threefold.outcome(), Outcome::InProgress);
    threefold.make_uci_move("b1a1").unwrap();
    threefold.make_uci_move("d8e8").unwrap();
    assert_eq!(threefold.outcome(), Outcome::InProgress);
    threefold.make_uci_move("a1b1").unwrap();
    threefold.make_uci_move("e8d8").unwrap();
    assert_eq!(threefold.outcome(), Outcome::InProgress);
    threefold.make_uci_move("b1a1").unwrap();
    threefold.make_uci_move("d8e8").unwrap();
    assert_eq!(threefold.outcome(), Outcome::RepetitionDraw);
}
