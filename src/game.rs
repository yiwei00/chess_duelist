use crate::board::{BitBoard, Side, Square};
use crate::moves::Move;
use core::fmt;

pub struct GameState {
    w_pawns: BitBoard,
    w_rooks: BitBoard,
    w_knights: BitBoard,
    w_bishops: BitBoard,
    w_queen: BitBoard,
    w_king: BitBoard,
    b_pawns: BitBoard,
    b_rooks: BitBoard,
    b_knights: BitBoard,
    b_bishops: BitBoard,
    b_queen: BitBoard,
    b_king: BitBoard,
    enpassant: Option<Square>,
    halfmove_clock: u8,
    castling: u8,
    turn: Side,
}

macro_rules! highlight_white {
    ($($arg:tt)*) => {
        format!("\x1b[30;107m{}\x1b[0m", format_args!($($arg)*))
    };
}

macro_rules! highlight_black {
    ($($arg:tt)*) => {
        format!("\x1b[97;40m{}\x1b[0m", format_args!($($arg)*))
    };
}

impl fmt::Debug for GameState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut outstr = String::new();
        for rank in (0..8).rev() {
            outstr += &format!("{} ", rank + 1);
            let mut rank_squares: Vec<String> = vec![];
            for file in 0..8 {
                let square: Square = Square::from(rank * 8 + file);
                if self.w_pawns.get_bit(square) > 0 {
                    rank_squares.push(highlight_white!("P"));
                } else if self.w_rooks.get_bit(square) > 0 {
                    rank_squares.push(highlight_white!("R"));
                } else if self.w_knights.get_bit(square) > 0 {
                    rank_squares.push(highlight_white!("N"));
                } else if self.w_bishops.get_bit(square) > 0 {
                    rank_squares.push(highlight_white!("B"));
                } else if self.w_queen.get_bit(square) > 0 {
                    rank_squares.push(highlight_white!("Q"));
                } else if self.w_king.get_bit(square) > 0 {
                    rank_squares.push(highlight_white!("K"));
                } else if self.b_pawns.get_bit(square) > 0 {
                    rank_squares.push(highlight_black!("P"));
                } else if self.b_rooks.get_bit(square) > 0 {
                    rank_squares.push(highlight_black!("R"));
                } else if self.b_knights.get_bit(square) > 0 {
                    rank_squares.push(highlight_black!("N"));
                } else if self.b_bishops.get_bit(square) > 0 {
                    rank_squares.push(highlight_black!("B"));
                } else if self.b_queen.get_bit(square) > 0 {
                    rank_squares.push(highlight_black!("Q"));
                } else if self.b_king.get_bit(square) > 0 {
                    rank_squares.push(highlight_black!("K"));
                } else {
                    rank_squares.push("X".to_string());
                }
            }
            outstr += &rank_squares.join(" ");
            outstr += "\n";
        }
        outstr += "  A B C D E F G H\n";
        outstr += &format!("turn: {}", self.turn);
        write!(f, "{}", outstr)
    }
}

impl GameState {
    pub fn new() -> Self {
        Self {
            w_pawns: BitBoard::new(0b11111111 << Square::A2 as u8),
            w_rooks: BitBoard::new(1 << Square::A1 as u8 | 1 << Square::H1 as u8),
            w_knights: BitBoard::new(1 << Square::B1 as u8 | 1 << Square::G1 as u8),
            w_bishops: BitBoard::new(1 << Square::C1 as u8 | 1 << Square::F1 as u8),
            w_queen: BitBoard::new(1 << Square::D1 as u8),
            w_king: BitBoard::new(1 << Square::E1 as u8),
            b_pawns: BitBoard::new(0b11111111 << Square::A7 as u8),
            b_rooks: BitBoard::new(1 << Square::A8 as u8 | 1 << Square::H8 as u8),
            b_knights: BitBoard::new(1 << Square::B8 as u8 | 1 << Square::G8 as u8),
            b_bishops: BitBoard::new(1 << Square::C8 as u8 | 1 << Square::F8 as u8),
            b_queen: BitBoard::new(1 << Square::D8 as u8),
            b_king: BitBoard::new(1 << Square::E8 as u8),
            enpassant: None,
            halfmove_clock: 0,
            castling: 0b1111,
            turn: Side::White,
        }
    }

    pub fn gen_legal_moves(&self) -> Vec<Move> {
        let mut moves = vec![];
        // Pawn attack
        // Pawn push
        // enpassant
        // knights
        // kings
        // rooks
        // bishops
        // queens

        moves
    }
}
