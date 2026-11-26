use core::fmt;
use std::{mem::transmute, ops};

#[derive(Clone, Copy, Default)]
pub struct BitBoard {
    board: u64,
}

#[repr(u8)]
#[rustfmt::skip]
#[derive(Clone, Copy)]
pub enum Square {
    A1, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8,
}

pub enum Side {
    White,
    Black,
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
    pub const fn new(board: u64) -> Self {
        Self { board }
    }

    pub fn get_bit<T: Into<u8> + Copy>(&self, idx: T) -> u8 {
        ((self.board >> idx.into()) & 1) as u8
    }

    pub fn get_next_pos(&self, start: Square) -> Option<Square> {
        for pos in (start as u8)..=63 {
            if self.board & (1 << pos) > 0 {
                return Some(Square::from(pos));
            }
        }
        None
    }
}
