use crate::lookup_tables::*;
use core::fmt;
use std::{mem::transmute, ops};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct BitBoard {
    board: u64,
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
        value.board
    }
}

impl From<u64> for BitBoard {
    fn from(value: u64) -> Self {
        Self { board: value }
    }
}

impl ops::Not for BitBoard {
    type Output = BitBoard;
    fn not(self) -> Self::Output {
        BitBoard { board: !self.board }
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
        outstr += "  A B C D E F G H\n";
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

    pub fn from_algebraic(algebraic: &str) -> Self {
        let normalized = algebraic.to_ascii_lowercase();
        if normalized.len() != 2 {
            panic!(
                "improper length for algebraic notation {}",
                normalized.len()
            );
        }
        match normalized.as_bytes() {
            [rank @ b'a'..=b'h', file @ b'0'..=b'8'] => Self::new(rank - b'a', file - b'0'),
            _ => panic!("algebraic notation improperly formatted `{algebraic}`"),
        }
    }
}

impl BitBoard {
    pub const fn new(board: u64) -> Self {
        Self { board }
    }

    pub fn get_bit<T: Into<u8> + Copy>(&self, idx: T) -> u8 {
        ((self.board >> idx.into()) & 1) as u8
    }

    pub fn active_squares_iter(&self) -> impl Iterator<Item = Square> {
        (0..64)
            .filter(|pos| self.board & (1 << pos) > 0)
            .map(Square::from)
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
    pub fn new() -> Self {
        Self::from_fen(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        )
    }

    pub fn from_fen(fen: &str) -> Self {
        let fen_parts: Vec<&str> = fen.split_whitespace().collect();
        if fen_parts.len() != 6 {
            panic!("invalid fen notation: need exactly 6 fields");
        }
        let piece_data = fen_parts[0].split('/');
        if piece_data.count() != 8 {
            panic!("invalid fen notation: piece data incorrect # of ranks")
        }

        let mut w_pawns: BitBoard = BitBoard::new(0);
        let mut w_rooks: BitBoard = BitBoard::new(0);
        let mut w_knights: BitBoard = BitBoard::new(0);
        let mut w_bishops: BitBoard = BitBoard::new(0);
        let mut w_queen: BitBoard = BitBoard::new(0);
        let mut w_king: BitBoard = BitBoard::new(0);
        let mut b_pawns: BitBoard = BitBoard::new(0);
        let mut b_rooks: BitBoard = BitBoard::new(0);
        let mut b_knights: BitBoard = BitBoard::new(0);
        let mut b_bishops: BitBoard = BitBoard::new(0);
        let mut b_queen: BitBoard = BitBoard::new(0);
        let mut b_king: BitBoard = BitBoard::new(0);
        for (idx, row) in fen_parts[0].split('/').enumerate() {
            let rank = RANK_8.checked_sub(idx as u8).unwrap();
            let mut sq_counter = 0;
            for c in row.chars() {
                if sq_counter > FILE_H {
                    panic!(
                        "invalid fen notation: {}-rank specifies over 8 squares",
                        rank + 1
                    );
                }
                let file = FILE_H.checked_sub(sq_counter).unwrap();
                if c.is_numeric() {
                    sq_counter += c.to_digit(10).unwrap() as u8;
                    continue;
                }
                match c {
                    'P' => w_pawns |= 1 << (rank * 8 + file),
                    'R' => w_rooks |= 1 << (rank * 8 + file),
                    'N' => w_knights |= 1 << (rank * 8 + file),
                    'B' => w_bishops |= 1 << (rank * 8 + file),
                    'Q' => w_queen |= 1 << (rank * 8 + file),
                    'K' => w_king |= 1 << (rank * 8 + file),
                    'p' => b_pawns |= 1 << (rank * 8 + file),
                    'r' => b_rooks |= 1 << (rank * 8 + file),
                    'n' => b_knights |= 1 << (rank * 8 + file),
                    'b' => b_bishops |= 1 << (rank * 8 + file),
                    'q' => b_queen |= 1 << (rank * 8 + file),
                    'k' => b_king |= 1 << (rank * 8 + file),
                    _ => panic!("invalid fen notation: '{c}' is not a known piece"),
                }
                sq_counter += 1;
            }
            if sq_counter != 8 {
                panic!(
                    "invalid fen notation: {}-rank has insufficient squares",
                    rank + 1
                )
            }
        }

        let turn = match fen_parts[1] {
            "w" | "W" => Side::White,
            "b" | "B" => Side::Black,
            _ => panic!(
                "invalid fen notation: '{}' is not a known side",
                fen_parts[1]
            ),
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
                _ => panic!("invalid fen notation: '{c}' is not a known castling option"),
            };
        }

        let enpassant: Option<Square> = match fen_parts[3] {
            "-" => None,
            _ => Some(Square::from_algebraic(fen_parts[3])),
        };

        let halfmove_clock: u8 = fen_parts[4].parse().unwrap();
        let fullmove_clock = fen_parts[5].parse().unwrap();

        Self {
            w_pawns,
            w_rooks,
            w_knights,
            w_bishops,
            w_queen,
            w_king,
            b_pawns,
            b_rooks,
            b_knights,
            b_bishops,
            b_queen,
            b_king,
            enpassant,
            halfmove_clock,
            fullmove_clock,
            castling,
            turn,
        }
    }

    pub fn to_fen(&self) -> String {
        unimplemented!()
    }

    pub fn all_whites(&self) -> BitBoard {
        self.w_pawns | self.w_rooks | self.w_knights | self.w_bishops | self.w_queen | self.w_king
    }

    pub fn all_blacks(&self) -> BitBoard {
        self.b_pawns | self.b_rooks | self.b_knights | self.b_bishops | self.b_queen | self.b_king
    }

    pub fn gen_pseudo_legal_moves(&self) -> Vec<Move> {
        let mut moves = vec![];
        let friendlies: BitBoard = match self.turn {
            Side::White => self.all_whites(),
            Side::Black => self.all_blacks(),
        };
        let enemies: BitBoard = match self.turn {
            Side::White => self.all_blacks(),
            Side::Black => self.all_whites(),
        };
        let all_pieces: BitBoard = friendlies | enemies;

        // Pawn attack
        let pawn_board: &BitBoard = match self.turn {
            Side::White => &self.w_pawns,
            Side::Black => &self.b_pawns,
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
            Side::White => &self.w_knights,
            Side::Black => &self.b_knights,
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
            Side::White => &self.w_king,
            Side::Black => &self.b_king,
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
            Side::White => self.w_rooks | self.w_queen,
            Side::Black => self.b_rooks | self.b_queen,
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
            Side::White => self.w_bishops | self.w_queen,
            Side::Black => self.b_bishops | self.b_queen,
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
}
