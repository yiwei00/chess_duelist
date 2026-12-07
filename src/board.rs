use crate::lookup_tables::*;
use anyhow::{Context, Result, bail};
use core::fmt;
use std::{mem::transmute, ops};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct BitBoard {
    data: u64,
}

#[allow(dead_code)]
pub const RANK_1: u8 = 0;
#[allow(dead_code)]
pub const RANK_2: u8 = 1;
#[allow(dead_code)]
pub const RANK_3: u8 = 2;
#[allow(dead_code)]
pub const RANK_4: u8 = 3;
#[allow(dead_code)]
pub const RANK_5: u8 = 4;
#[allow(dead_code)]
pub const RANK_6: u8 = 5;
#[allow(dead_code)]
pub const RANK_7: u8 = 6;
#[allow(dead_code)]
pub const RANK_8: u8 = 7;

#[allow(dead_code)]
pub const FILE_A: u8 = 0;
#[allow(dead_code)]
pub const FILE_B: u8 = 1;
#[allow(dead_code)]
pub const FILE_C: u8 = 2;
#[allow(dead_code)]
pub const FILE_D: u8 = 3;
#[allow(dead_code)]
pub const FILE_E: u8 = 4;
#[allow(dead_code)]
pub const FILE_F: u8 = 5;
#[allow(dead_code)]
pub const FILE_G: u8 = 6;
#[allow(dead_code)]
pub const FILE_H: u8 = 7;

#[repr(u8)]
#[rustfmt::skip]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    White,
    Black,
}

#[derive(Clone, Copy, Debug)]
pub enum MoveKind {
    Quiet,
    PawnDoublePush,
    KingCastle,
    QueenCastle,
    Capture,
    EnPassant,
    PromoRook,
    PromoKnight,
    PromoBishop,
    PromoQueen,
    CapturePromoRook,
    CapturePromoKnight,
    CapturePromoBishop,
    CapturePromoQueen,
}

#[derive(Clone, Copy, Debug)]
pub enum PieceKind {
    WPawn,
    WRook,
    WKnight,
    WBishop,
    WQueen,
    WKing,
    BPawn,
    BRook,
    BKnight,
    BBishop,
    BQueen,
    BKing,
}

#[derive(Clone, Copy)]
pub struct Move {
    from: Square,
    to: Square,
    kind: MoveKind,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Board {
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
}

#[derive(Clone, PartialEq, Eq)]
pub struct Position {
    board: Board,
    enpassant: Option<Square>,
    halfmove_clock: u8,
    fullmove_clock: u32,
    castling: u8,
    turn: Side,
}

impl From<Square> for u8 {
    fn from(value: Square) -> Self {
        value as u8
    }
}

impl From<Square> for usize {
    fn from(value: Square) -> Self {
        value as u8 as usize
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
        value.data
    }
}

impl From<u64> for BitBoard {
    fn from(value: u64) -> Self {
        Self { data: value }
    }
}

impl ops::Not for BitBoard {
    type Output = BitBoard;
    fn not(self) -> Self::Output {
        BitBoard { data: !self.data }
    }
}

impl<T> ops::BitAnd<T> for BitBoard
where
    u64: ops::BitAnd<T, Output = u64>,
{
    type Output = BitBoard;
    fn bitand(self, rhs: T) -> Self::Output {
        BitBoard {
            data: self.data & rhs,
        }
    }
}

impl ops::BitAnd<BitBoard> for BitBoard {
    type Output = BitBoard;
    fn bitand(self, rhs: BitBoard) -> BitBoard {
        BitBoard {
            data: self.data & rhs.data,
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
            data: self.data | rhs,
        }
    }
}

impl ops::BitOr<BitBoard> for BitBoard {
    type Output = BitBoard;
    fn bitor(self, rhs: BitBoard) -> BitBoard {
        BitBoard {
            data: self.data | rhs.data,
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
            data: self.data ^ rhs,
        }
    }
}

impl ops::BitXor<BitBoard> for BitBoard {
    type Output = BitBoard;
    fn bitxor(self, rhs: BitBoard) -> BitBoard {
        BitBoard {
            data: self.data ^ rhs.data,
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
        (self.data << rhs).into()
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
        (self.data >> rhs).into()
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

impl fmt::Debug for Board {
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
        outstr += "  A B C D E F G H";
        write!(f, "{}", outstr)
    }
}

impl fmt::Debug for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut outstr = format!("{:?}\n", self.board);
        outstr += &format!("turn: {}", self.turn);
        write!(f, "{}", outstr)
    }
}

impl Square {
    pub fn rank(self) -> u8 {
        (self as u8) / 8
    }

    pub fn file(self) -> u8 {
        (self as u8) % 8
    }

    pub fn new(rank: u8, file: u8) -> Self {
        Square::from(rank * 8 + file)
    }

    pub fn from_algebraic(algebraic: &str) -> Result<Self> {
        let normalized = algebraic.to_ascii_lowercase();
        if normalized.len() != 2 {
            bail!(
                "improper length for algebraic notation {}",
                normalized.len()
            )
        }
        match normalized.as_bytes() {
            [rank @ b'a'..=b'h', file @ b'0'..=b'8'] => Ok(Self::new(rank - b'a', file - b'0')),
            _ => bail!("algebraic notation improperly formatted `{algebraic}`"),
        }
    }
}

impl MoveKind {
    pub fn is_capture(&self) -> bool {
        matches!(
            self,
            Self::Capture
                | Self::CapturePromoRook
                | Self::CapturePromoKnight
                | Self::CapturePromoBishop
                | Self::CapturePromoQueen
                | Self::EnPassant
        )
    }
}

impl PieceKind {
    pub fn side(&self) -> Side {
        match self {
            Self::WPawn
            | Self::WRook
            | Self::WKnight
            | Self::WBishop
            | Self::WQueen
            | Self::WKing => Side::White,
            Self::BPawn
            | Self::BRook
            | Self::BKnight
            | Self::BBishop
            | Self::BQueen
            | Self::BKing => Side::Black,
        }
    }
}

impl BitBoard {
    pub const fn new(data: u64) -> Self {
        Self { data }
    }

    pub const fn zero() -> Self {
        Self { data: 0u64 }
    }

    pub fn with(self, sq: Square) -> Self {
        Self {
            data: self.data | (1 << sq as usize),
        }
    }

    pub fn get_bit<T: Into<u8> + Copy>(&self, idx: T) -> u8 {
        ((self.data >> idx.into()) & 1) as u8
    }

    pub fn active_squares_iter(&self) -> impl Iterator<Item = Square> {
        (0..64)
            .filter(|pos| self.data & (1 << pos) > 0)
            .map(Square::from)
    }

    pub fn get_next_pos(&self, start: Square) -> Option<Square> {
        for pos in (start as u8)..=63 {
            if self.data & (1 << pos) > 0 {
                return Some(Square::from(pos));
            }
        }
        None
    }
}

impl Move {
    pub fn new(from: Square, to: Square, kind: MoveKind) -> Self {
        Self { from, to, kind }
    }

    pub fn from(&self) -> Square {
        self.from
    }

    pub fn to(&self) -> Square {
        self.to
    }

    pub fn kind(&self) -> MoveKind {
        self.kind
    }
}

fn calc_blocker_key(mask: &BitBoard, blockers: &BitBoard) -> usize {
    let mut key: usize = 0;
    for (key_bit, mask_sq) in mask.active_squares_iter().enumerate() {
        if blockers.get_bit(mask_sq) > 0 {
            key |= 1 << key_bit;
        }
    }
    key
}

impl Board {
    pub fn all_whites(&self) -> BitBoard {
        self.w_pawns | self.w_rooks | self.w_knights | self.w_bishops | self.w_queen | self.w_king
    }

    pub fn all_blacks(&self) -> BitBoard {
        self.b_pawns | self.b_rooks | self.b_knights | self.b_bishops | self.b_queen | self.b_king
    }

    pub fn all_pieces(&self) -> BitBoard {
        self.all_whites() | self.all_blacks()
    }

    pub fn get_attack_board(&self, side: Side) -> BitBoard {
        let mut attack_board = BitBoard::zero();
        let all_pieces = self.all_pieces();

        // pawn attacks
        let enemy_pawns: &BitBoard = match side {
            Side::White => &self.w_pawns,
            Side::Black => &self.b_pawns,
        };
        let enemy_pawn_attacks: &[BitBoard; 64] = match side {
            Side::White => &WPAWN_ATTACKS,
            Side::Black => &BPAWN_ATTACKS,
        };
        for pawn_pos in enemy_pawns.active_squares_iter() {
            attack_board |= enemy_pawn_attacks[pawn_pos as usize];
        }

        // knight attacks
        let enemy_knights: &BitBoard = match side {
            Side::White => &self.w_knights,
            Side::Black => &self.b_knights,
        };
        for knight_pos in enemy_knights.active_squares_iter() {
            attack_board |= KNIGHT_ATTACKS[knight_pos as usize];
        }

        // horizontal attacks
        let enemy_rook_queens: BitBoard = match side {
            Side::White => self.w_rooks | self.w_queen,
            Side::Black => self.b_rooks | self.b_queen,
        };
        for rook_pos in enemy_rook_queens.active_squares_iter() {
            let mask = ROOK_BLOCKER_MASKS[rook_pos as usize];
            let blockers = all_pieces & mask;
            let blocker_idx = calc_blocker_key(&mask, &blockers);
            attack_board |= ROOK_ATTACKS[rook_pos as usize][blocker_idx];
        }

        // diagonal attacks
        let enemy_bishop_queens: BitBoard = match side {
            Side::White => self.w_bishops | self.w_queen,
            Side::Black => self.b_bishops | self.b_queen,
        };
        for bishop_pos in enemy_bishop_queens.active_squares_iter() {
            let mask = BISHOP_BLOCKER_MASKS[bishop_pos as usize];
            let blockers = all_pieces & mask;
            let blocker_idx = calc_blocker_key(&mask, &blockers);
            attack_board |= BISHOP_ATTACKS[bishop_pos as usize][blocker_idx];
        }

        // King attacks
        let enemey_king = match side {
            Side::White => self.w_king,
            Side::Black => self.b_king,
        };
        for king_pos in enemey_king.active_squares_iter() {
            attack_board |= KING_ATTACKS[king_pos as usize];
        }

        attack_board
    }

    pub fn is_in_check(&self, side: Side) -> bool {
        let enemy_attacks = match side {
            Side::White => self.get_attack_board(Side::Black),
            Side::Black => self.get_attack_board(Side::White),
        };
        let active_king: &BitBoard = match side {
            Side::White => &self.w_king,
            Side::Black => &self.b_king,
        };
        (*active_king & enemy_attacks).data > 0
    }

    pub fn piece_at(&self, sq: Square) -> Option<PieceKind> {
        for pos in self.w_pawns.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::WPawn);
            }
        }
        for pos in self.w_rooks.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::WRook);
            }
        }
        for pos in self.w_knights.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::WKnight);
            }
        }
        for pos in self.w_bishops.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::WBishop);
            }
        }
        for pos in self.w_queen.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::WQueen);
            }
        }
        for pos in self.w_king.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::WKing);
            }
        }

        for pos in self.b_pawns.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::BPawn);
            }
        }
        for pos in self.b_rooks.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::BRook);
            }
        }
        for pos in self.b_knights.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::BKnight);
            }
        }
        for pos in self.b_bishops.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::BBishop);
            }
        }
        for pos in self.b_queen.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::BQueen);
            }
        }
        for pos in self.b_king.active_squares_iter() {
            if sq == pos {
                return Some(PieceKind::BKing);
            }
        }

        None
    }

    pub fn get_mut_bitboard(&mut self, piece: PieceKind) -> &mut BitBoard {
        match piece {
            PieceKind::WPawn => &mut self.w_pawns,
            PieceKind::WRook => &mut self.w_rooks,
            PieceKind::WKnight => &mut self.w_knights,
            PieceKind::WBishop => &mut self.w_bishops,
            PieceKind::WQueen => &mut self.w_queen,
            PieceKind::WKing => &mut self.w_king,
            PieceKind::BPawn => &mut self.b_pawns,
            PieceKind::BRook => &mut self.b_rooks,
            PieceKind::BKnight => &mut self.b_knights,
            PieceKind::BBishop => &mut self.b_bishops,
            PieceKind::BQueen => &mut self.b_queen,
            PieceKind::BKing => &mut self.b_king,
        }
    }

    pub fn pop_piece(&mut self, sq: Square) -> Option<PieceKind> {
        let piece_opt = self.piece_at(sq);
        if let Some(piece) = piece_opt {
            let to_update = self.get_mut_bitboard(piece);
            *to_update &= !(1u64 << sq as usize);
        }
        piece_opt
    }

    pub fn upsert_piece(&mut self, piece: PieceKind, sq: Square) {
        self.pop_piece(sq);
        let to_update = self.get_mut_bitboard(piece);
        *to_update |= 1u64 << sq as usize;
    }

    // physically moves the piece at `from` into `to`
    // panics if `from` is empty, replaces any piece at `to`
    pub fn move_piece(&mut self, from: Square, to: Square) {
        let popped = self.pop_piece(from).unwrap();
        self.upsert_piece(popped, to);
    }

    pub fn apply_move(&mut self, mv: Move) {
        match mv.kind() {
            MoveKind::Quiet | MoveKind::PawnDoublePush | MoveKind::Capture => {
                self.move_piece(mv.from(), mv.to());
            }
            MoveKind::KingCastle => {
                // castle side only differs on rank
                let rank = mv.from().rank();
                // move king
                self.move_piece(mv.from(), mv.to());
                // move rook
                self.move_piece(Square::new(rank, FILE_H), Square::new(rank, FILE_F));
            }
            MoveKind::QueenCastle => {
                // castle side only differs on rank
                let rank = mv.from().rank();
                // move king
                self.move_piece(mv.from(), mv.to());
                // move rook
                self.move_piece(Square::new(rank, FILE_A), Square::new(rank, FILE_D));
            }
            MoveKind::EnPassant => {
                // remove captured pawn
                let ep_rank = mv.from().rank();
                let ep_file = mv.to().file();
                self.pop_piece(Square::new(ep_rank, ep_file));
                // move pawn
                self.move_piece(mv.from(), mv.to());
            }
            MoveKind::PromoRook | MoveKind::CapturePromoRook => {
                let promo_piece = self.pop_piece(mv.from()).unwrap();
                match promo_piece.side() {
                    Side::White => self.upsert_piece(PieceKind::WRook, mv.to()),
                    Side::Black => self.upsert_piece(PieceKind::BRook, mv.to()),
                }
            }
            MoveKind::PromoKnight | MoveKind::CapturePromoKnight => {
                let promo_piece = self.pop_piece(mv.from()).unwrap();
                match promo_piece.side() {
                    Side::White => self.upsert_piece(PieceKind::WKnight, mv.to()),
                    Side::Black => self.upsert_piece(PieceKind::BKnight, mv.to()),
                }
            }
            MoveKind::PromoBishop | MoveKind::CapturePromoBishop => {
                let promo_piece = self.pop_piece(mv.from()).unwrap();
                match promo_piece.side() {
                    Side::White => self.upsert_piece(PieceKind::WBishop, mv.to()),
                    Side::Black => self.upsert_piece(PieceKind::BBishop, mv.to()),
                }
            }
            MoveKind::PromoQueen | MoveKind::CapturePromoQueen => {
                let promo_piece = self.pop_piece(mv.from()).unwrap();
                match promo_piece.side() {
                    Side::White => self.upsert_piece(PieceKind::WQueen, mv.to()),
                    Side::Black => self.upsert_piece(PieceKind::BQueen, mv.to()),
                }
            }
        }
    }

    pub fn with_move(self, mv: Move) -> Self {
        let mut copy = self.clone();
        copy.apply_move(mv);
        copy
    }
}

impl Position {
    pub fn new() -> Self {
        let board = Board {
            w_pawns: BitBoard::zero()
                .with(Square::A2)
                .with(Square::B2)
                .with(Square::C2)
                .with(Square::D2)
                .with(Square::E2)
                .with(Square::F2)
                .with(Square::G2)
                .with(Square::H2),
            w_rooks: BitBoard::zero().with(Square::A1).with(Square::H1),
            w_knights: BitBoard::zero().with(Square::B1).with(Square::G1),
            w_bishops: BitBoard::zero().with(Square::C1).with(Square::F1),
            w_queen: BitBoard::zero().with(Square::D1),
            w_king: BitBoard::zero().with(Square::E1),
            b_pawns: BitBoard::zero()
                .with(Square::A7)
                .with(Square::B7)
                .with(Square::C7)
                .with(Square::D7)
                .with(Square::E7)
                .with(Square::F7)
                .with(Square::G7)
                .with(Square::H7),
            b_rooks: BitBoard::zero().with(Square::A8).with(Square::H8),
            b_knights: BitBoard::zero().with(Square::B8).with(Square::G8),
            b_bishops: BitBoard::zero().with(Square::C8).with(Square::F8),
            b_queen: BitBoard::zero().with(Square::D8),
            b_king: BitBoard::zero().with(Square::E8),
        };
        Self {
            board,
            enpassant: None,
            halfmove_clock: 1,
            fullmove_clock: 0,
            castling: 0b1111,
            turn: Side::White,
        }
    }

    pub fn from_fen(fen: &str) -> Result<Self> {
        let fen_parts: Vec<&str> = fen.split_whitespace().collect();
        if fen_parts.len() != 6 {
            bail!("need exactly 6 fields");
        }
        let piece_data = fen_parts[0].split('/');
        if piece_data.count() != 8 {
            bail!("piece data incorrect # of ranks")
        }

        let mut board = Board {
            w_pawns: BitBoard::zero(),
            w_rooks: BitBoard::zero(),
            w_knights: BitBoard::zero(),
            w_bishops: BitBoard::zero(),
            w_queen: BitBoard::zero(),
            w_king: BitBoard::zero(),
            b_pawns: BitBoard::zero(),
            b_rooks: BitBoard::zero(),
            b_knights: BitBoard::zero(),
            b_bishops: BitBoard::zero(),
            b_queen: BitBoard::zero(),
            b_king: BitBoard::zero(),
        };

        for (idx, row) in fen_parts[0].split('/').enumerate() {
            let rank = RANK_8.checked_sub(idx as u8).unwrap();
            let mut file = 0;
            for c in row.chars() {
                if file > FILE_H {
                    bail!("rank {} specifies over 8 squares", rank + 1);
                }
                if c.is_numeric() {
                    file += c.to_digit(10).unwrap() as u8;
                    continue;
                }
                let target_board: &mut BitBoard = match c {
                    'P' => &mut board.w_pawns,
                    'R' => &mut board.w_rooks,
                    'N' => &mut board.w_knights,
                    'B' => &mut board.w_bishops,
                    'Q' => &mut board.w_queen,
                    'K' => &mut board.w_king,
                    'p' => &mut board.b_pawns,
                    'r' => &mut board.b_rooks,
                    'n' => &mut board.b_knights,
                    'b' => &mut board.b_bishops,
                    'q' => &mut board.b_queen,
                    'k' => &mut board.b_king,
                    _ => bail!("'{c}' is not a known piece"),
                };
                *target_board = target_board.with(Square::new(rank, file));
                file += 1;
            }
            if file != 8 {
                bail!("rank {} has insufficient squares", rank + 1)
            }
        }

        let turn = match fen_parts[1] {
            "w" | "W" => Side::White,
            "b" | "B" => Side::Black,
            _ => bail!("'{}' is not a known side", fen_parts[1]),
        };

        let mut castling: u8 = 0;
        for c in fen_parts[2].chars() {
            match c {
                'K' => castling |= 0b1000,
                'Q' => castling |= 0b0100,
                'k' => castling |= 0b0010,
                'q' => castling |= 0b0001,
                '-' => {
                    castling = 0;
                    break;
                }
                _ => bail!("'{c}' is not a known castling option"),
            };
        }

        let enpassant: Option<Square> = match fen_parts[3] {
            "-" => None,
            _ => {
                let ep_sq =
                    Square::from_algebraic(fen_parts[3]).context("parsing en passant sq")?;
                Some(ep_sq)
            }
        };

        let halfmove_clock: u8 = fen_parts[4].parse().unwrap();
        let fullmove_clock = fen_parts[5].parse().unwrap();

        Ok(Self {
            board,
            enpassant,
            halfmove_clock,
            fullmove_clock,
            castling,
            turn,
        })
    }

    pub fn to_fen(&self) -> String {
        unimplemented!()
    }

    fn gen_pseudo_legal_moves(&self) -> Vec<Move> {
        let mut moves = vec![];
        let friendlies: BitBoard = match self.turn {
            Side::White => self.board.all_whites(),
            Side::Black => self.board.all_blacks(),
        };
        let enemies: BitBoard = match self.turn {
            Side::White => self.board.all_blacks(),
            Side::Black => self.board.all_whites(),
        };
        let all_pieces: BitBoard = self.board.all_pieces();

        // Pawn attack
        let pawn_board: &BitBoard = match self.turn {
            Side::White => &self.board.w_pawns,
            Side::Black => &self.board.b_pawns,
        };
        let pawn_attack_boards: &[BitBoard; 64] = match self.turn {
            Side::White => &WPAWN_ATTACKS,
            Side::Black => &BPAWN_ATTACKS,
        };
        for from_sq in pawn_board.active_squares_iter() {
            let attack_board = pawn_attack_boards[usize::from(from_sq)] & enemies;
            for attack_sq in attack_board.active_squares_iter() {
                if attack_sq.rank() != RANK_1 || attack_sq.rank() != RANK_8 {
                    moves.push(Move::new(from_sq, attack_sq, MoveKind::Capture))
                } else {
                    moves.extend([
                        Move::new(from_sq, attack_sq, MoveKind::CapturePromoRook),
                        Move::new(from_sq, attack_sq, MoveKind::CapturePromoBishop),
                        Move::new(from_sq, attack_sq, MoveKind::CapturePromoKnight),
                        Move::new(from_sq, attack_sq, MoveKind::CapturePromoQueen),
                    ]);
                }
            }
        }
        // Pawn push + EP
        let pawn_dir = match self.turn {
            Side::White => 1,
            Side::Black => u8::MAX,
        };
        for from_sq in pawn_board.active_squares_iter() {
            let to_rank = from_sq.rank().wrapping_add(pawn_dir);
            if !(RANK_1..=RANK_8).contains(&to_rank) {
                continue;
            }
            let to_sq = Square::new(to_rank, from_sq.file());
            if all_pieces.get_bit(to_sq) == 1 {
                continue;
            }
            if to_sq.rank() == RANK_1 || to_sq.rank() == RANK_8 {
                moves.extend([
                    Move::new(from_sq, to_sq, MoveKind::PromoRook),
                    Move::new(from_sq, to_sq, MoveKind::PromoBishop),
                    Move::new(from_sq, to_sq, MoveKind::PromoKnight),
                    Move::new(from_sq, to_sq, MoveKind::PromoQueen),
                ]);
            } else {
                moves.push(Move::new(from_sq, to_sq, MoveKind::Quiet));
            }
            if (self.turn == Side::White && from_sq.rank() == RANK_2)
                || (self.turn == Side::Black && from_sq.rank() == RANK_7)
            {
                let dpush_sq = Square::new(to_rank.wrapping_add(pawn_dir), from_sq.file());
                if all_pieces.get_bit(dpush_sq) == 1 {
                    continue;
                }
                moves.push(Move::new(from_sq, dpush_sq, MoveKind::PawnDoublePush));
            }
        }
        // enpassant
        if let Some(ep_sq) = self.enpassant {
            let mut ep_from: Vec<Square> = vec![];
            let ep_rank = ep_sq.rank().wrapping_sub(pawn_dir);
            if ep_sq.file() != FILE_A {
                ep_from.push(Square::new(ep_rank, ep_sq.file() - 1));
            }
            if ep_sq.file() != FILE_H {
                ep_from.push(Square::new(ep_rank, ep_sq.file() + 1));
            }
            for from_sq in ep_from {
                if pawn_board.get_bit(from_sq) > 0 {
                    moves.push(Move::new(from_sq, ep_sq, MoveKind::EnPassant));
                }
            }
        }
        // knights
        let knight_board: &BitBoard = match self.turn {
            Side::White => &self.board.w_knights,
            Side::Black => &self.board.b_knights,
        };
        for from_sq in knight_board.active_squares_iter() {
            let attack_board = KNIGHT_ATTACKS[from_sq as usize] & !friendlies;
            for to_sq in attack_board.active_squares_iter() {
                let kind = if enemies.get_bit(to_sq) > 0 {
                    MoveKind::Capture
                } else {
                    MoveKind::Quiet
                };
                moves.push(Move::new(from_sq, to_sq, kind));
            }
        }
        // kings
        let king_board: &BitBoard = match self.turn {
            Side::White => &self.board.w_king,
            Side::Black => &self.board.b_king,
        };
        for from_sq in king_board.active_squares_iter() {
            let attack_board = KING_ATTACKS[from_sq as usize] & !friendlies;
            for to_sq in attack_board.active_squares_iter() {
                let kind = if enemies.get_bit(to_sq) > 0 {
                    MoveKind::Capture
                } else {
                    MoveKind::Quiet
                };
                moves.push(Move::new(from_sq, to_sq, kind));
            }
        }
        // rooks + horizontal queens
        let rook_board: BitBoard = match self.turn {
            Side::White => self.board.w_rooks | self.board.w_queen,
            Side::Black => self.board.b_rooks | self.board.b_queen,
        };
        for from_sq in rook_board.active_squares_iter() {
            let mask = ROOK_BLOCKER_MASKS[from_sq as usize];
            let blockers = all_pieces & mask;
            let blocker_idx = calc_blocker_key(&mask, &blockers);
            let attack_board =
                ROOK_ATTACKS[from_sq as usize][blocker_idx] & !(blockers & friendlies);
            for to_sq in attack_board.active_squares_iter() {
                let kind = if enemies.get_bit(to_sq) > 0 {
                    MoveKind::Capture
                } else {
                    MoveKind::Quiet
                };
                moves.push(Move::new(from_sq, to_sq, kind));
            }
        }
        // bishops + diagonal queens
        let bishop_board: BitBoard = match self.turn {
            Side::White => self.board.w_bishops | self.board.w_queen,
            Side::Black => self.board.b_bishops | self.board.b_queen,
        };
        for from_sq in bishop_board.active_squares_iter() {
            let mask = BISHOP_BLOCKER_MASKS[from_sq as usize];
            let blockers = all_pieces & mask;
            let blocker_idx = calc_blocker_key(&mask, &blockers);
            let attack_board =
                BISHOP_ATTACKS[from_sq as usize][blocker_idx] & !(blockers & friendlies);
            for to_sq in attack_board.active_squares_iter() {
                let kind = if enemies.get_bit(to_sq) > 0 {
                    MoveKind::Capture
                } else {
                    MoveKind::Quiet
                };
                moves.push(Move::new(from_sq, to_sq, kind));
            }
        }
        // castling
        if self.turn == Side::White {
            if (self.castling & 0b1000) > 0 {
                // white king side
                if (all_pieces.get_bit(Square::F1) | all_pieces.get_bit(Square::G1)) == 0 {
                    moves.push(Move::new(Square::E1, Square::G1, MoveKind::KingCastle));
                }
            }
            if (self.castling & 0b0100) > 0 {
                // white queen side
                if (all_pieces.get_bit(Square::B1)
                    | all_pieces.get_bit(Square::C1)
                    | all_pieces.get_bit(Square::D1))
                    == 0
                {
                    moves.push(Move::new(Square::E1, Square::C1, MoveKind::QueenCastle));
                }
            }
        }
        if self.turn == Side::Black {
            if (self.castling & 0b0010) > 0 {
                // black king side
                if (all_pieces.get_bit(Square::F8) | all_pieces.get_bit(Square::G8)) == 0 {
                    moves.push(Move::new(Square::E8, Square::G8, MoveKind::KingCastle));
                }
            }
            if (self.castling & 0b0001) > 0 {
                // black queen side
                if (all_pieces.get_bit(Square::B8)
                    | all_pieces.get_bit(Square::C8)
                    | all_pieces.get_bit(Square::D8))
                    == 0
                {
                    moves.push(Move::new(Square::E8, Square::C8, MoveKind::QueenCastle));
                }
            }
        }

        moves
    }

    // assumes the move mv is generated from pseudolegal move gen
    fn is_move_legal(&self, mv: Move) -> bool {
        let after_move_board = self.board.clone().with_move(mv);
        if after_move_board.is_in_check(self.turn) {
            return false;
        }

        match mv.kind() {
            MoveKind::KingCastle => {
                let rank = mv.from().rank();
                let enemy_attacks = match self.turn {
                    Side::White => after_move_board.get_attack_board(Side::Black),
                    Side::Black => after_move_board.get_attack_board(Side::White),
                };
                let kcastle_squares = BitBoard::zero()
                    .with(Square::new(rank, FILE_E))
                    .with(Square::new(rank, FILE_F))
                    .with(Square::new(rank, FILE_G));
                (enemy_attacks & kcastle_squares).data > 0
            }
            MoveKind::QueenCastle => {
                let rank = mv.from().rank();
                let enemy_attacks = match self.turn {
                    Side::White => after_move_board.get_attack_board(Side::Black),
                    Side::Black => after_move_board.get_attack_board(Side::White),
                };
                let kcastle_squares = BitBoard::zero()
                    .with(Square::new(rank, FILE_E))
                    .with(Square::new(rank, FILE_D))
                    .with(Square::new(rank, FILE_C));
                (enemy_attacks & kcastle_squares).data > 0
            }
            _ => true,
        }
    }

    pub fn gen_legal_moves(&self) -> Vec<Move> {
        self.gen_pseudo_legal_moves()
            .into_iter()
            .filter(|mv| self.is_move_legal(*mv))
            .collect()
    }
}
