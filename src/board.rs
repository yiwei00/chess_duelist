use core::fmt;
use std::{mem::transmute, ops, println, process::Output, vec};

#[derive(Clone, Copy, Default)]
pub struct BitBoard {
    board: u64,
}

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum Square {
    A1,
    B1,
    C1,
    D1,
    E1,
    F1,
    G1,
    H1,
    A2,
    B2,
    C2,
    D2,
    E2,
    F2,
    G2,
    H2,
    A3,
    B3,
    C3,
    D3,
    E3,
    F3,
    G3,
    H3,
    A4,
    B4,
    C4,
    D4,
    E4,
    F4,
    G4,
    H4,
    A5,
    B5,
    C5,
    D5,
    E5,
    F5,
    G5,
    H5,
    A6,
    B6,
    C6,
    D6,
    E6,
    F6,
    G6,
    H6,
    A7,
    B7,
    C7,
    D7,
    E7,
    F7,
    G7,
    H7,
    A8,
    B8,
    C8,
    D8,
    E8,
    F8,
    G8,
    H8,
}

pub enum Side {
    White,
    Black,
}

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

impl From<Square> for u8 {
    fn from(value: Square) -> Self {
        value as u8
    }
}

impl From<u8> for Square {
    fn from(value: u8) -> Self {
        unsafe { transmute(value & 0b111111) }
    }
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let side_str = match *self {
            Self::White => "White",
            Self::Black => "Black",
        };
        write!(f, "{}", side_str)
    }
}

impl From<BitBoard> for u64 {
    fn from(value: BitBoard) -> Self {
        value.board
    }
}

impl From<u64> for BitBoard {
    fn from(value: u64) -> Self {
        Self { board: value }
    }
}

impl<T> ops::BitAnd<T> for BitBoard
where
    u64: ops::BitAnd<T, Output = u64>,
{
    type Output = BitBoard;
    fn bitand(self, rhs: T) -> Self::Output {
        BitBoard {
            board: self.board & rhs,
        }
    }
}

impl ops::BitAnd<BitBoard> for BitBoard {
    type Output = BitBoard;
    fn bitand(self, rhs: BitBoard) -> BitBoard {
        BitBoard {
            board: self.board & rhs.board,
        }
    }
}

impl<T> ops::BitAndAssign<T> for BitBoard
where
    BitBoard: ops::BitAnd<T, Output = BitBoard>,
{
    fn bitand_assign(&mut self, rhs: T) {
        *self = *self & rhs;
    }
}

impl<T> ops::BitOr<T> for BitBoard
where
    u64: ops::BitOr<T, Output = u64>,
{
    type Output = BitBoard;
    fn bitor(self, rhs: T) -> Self::Output {
        BitBoard {
            board: self.board | rhs,
        }
    }
}

impl ops::BitOr<BitBoard> for BitBoard {
    type Output = BitBoard;
    fn bitor(self, rhs: BitBoard) -> BitBoard {
        BitBoard {
            board: self.board | rhs.board,
        }
    }
}

impl<T> ops::BitOrAssign<T> for BitBoard
where
    BitBoard: ops::BitOr<T, Output = BitBoard>,
{
    fn bitor_assign(&mut self, rhs: T) {
        *self = *self | rhs;
    }
}

impl<T> ops::BitXor<T> for BitBoard
where
    u64: ops::BitXor<T, Output = u64>,
{
    type Output = BitBoard;
    fn bitxor(self, rhs: T) -> Self::Output {
        BitBoard {
            board: self.board ^ rhs,
        }
    }
}

impl ops::BitXor<BitBoard> for BitBoard {
    type Output = BitBoard;
    fn bitxor(self, rhs: BitBoard) -> BitBoard {
        BitBoard {
            board: self.board ^ rhs.board,
        }
    }
}

impl<T> ops::BitXorAssign<T> for BitBoard
where
    BitBoard: ops::BitXor<T, Output = BitBoard>,
{
    fn bitxor_assign(&mut self, rhs: T) {
        *self = *self ^ rhs;
    }
}

impl<T> ops::Shl<T> for BitBoard
where
    u64: ops::Shl<T, Output = u64>,
{
    type Output = BitBoard;
    fn shl(self, rhs: T) -> BitBoard {
        (self.board << rhs).into()
    }
}

impl<T> ops::ShlAssign<T> for BitBoard
where
    BitBoard: ops::Shl<T, Output = BitBoard>,
{
    fn shl_assign(&mut self, rhs: T) {
        *self = *self << rhs
    }
}

impl<T> ops::Shr<T> for BitBoard
where
    u64: ops::Shr<T, Output = u64>,
{
    type Output = BitBoard;
    fn shr(self, rhs: T) -> Self::Output {
        (self.board >> rhs).into()
    }
}

impl<T> ops::ShrAssign<T> for BitBoard
where
    BitBoard: ops::Shr<T, Output = BitBoard>,
{
    fn shr_assign(&mut self, rhs: T) {
        *self = *self >> rhs
    }
}

impl fmt::Debug for BitBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut outstr = String::new();
        for rank in (0..8).rev() {
            outstr += &(rank + 1).to_string();
            outstr += " ";
            for file in 0..8 {
                outstr += if self.get_bit(rank * 8 + file) > 0 {
                    "1"
                } else {
                    "0"
                };
            }
            outstr += "\n";
        }
        outstr += "  ABCDEFGH";
        write!(f, "{}", outstr)
    }
}

impl BitBoard {
    pub fn new(board: u64) -> Self {
        Self { board }
    }

    pub fn get_bit<T: Into<u8> + Copy>(&self, idx: T) -> u8 {
        ((self.board >> idx.into()) & 1) as u8
    }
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
}
