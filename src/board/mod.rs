use crate::lookup_tables::*;
use crate::zobrist::*;
use anyhow::anyhow;
use anyhow::{Context, Result, bail};
use core::fmt;
use std::sync::OnceLock;
use std::{collections::HashMap, hash::Hash, mem::transmute, ops};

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
pub const RANK_NAMES: [&str; 8] = ["1", "2", "3", "4", "5", "6", "7", "8"];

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
pub const FILE_NAMES: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];

pub const STARTPOS_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

type PieceList = [Option<PieceKind>; 64];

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    InProgress,
    Stalemate,
    MaterialDraw,
    RepetitionDraw,
    FiftyMovesDraw,
    CheckmateWhite,
    CheckmateBlack,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    from: Square,
    to: Square,
    kind: MoveKind,
}

#[derive(Clone, Copy)]
pub struct UnmakeHint {
    captured: Option<PieceKind>,
    kind: MoveKind,
    enpassant: Option<Square>,
    castling: u8,
    halfmove_clock: u8,
}

#[derive(Clone)]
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
    piece_list: PieceList,
}

struct BoardBuilder {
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

#[derive(Clone, Copy, PartialEq, Eq)]
struct PositionCore {
    boards: [BitBoard; 12],
    turn: Side,
    ep_file: Option<u8>,
    castling: u8,
}

#[derive(Clone)]
pub struct Position {
    board: Board,
    enpassant: Option<Square>,
    halfmove_clock: u8,
    fullmove_clock: u32,
    castling: u8,
    turn: Side,
    legal_moves: OnceLock<Vec<Move>>,
    unmake_hint_stack: Vec<UnmakeHint>,
    repetition: HashMap<PositionCore, u8>,
    has_threefold: bool,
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

impl fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_algebraic())
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_uci())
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

impl PartialEq for Board {
    fn eq(&self, other: &Self) -> bool {
        let my_bb = self.bitboard_array_ref();
        let other_bb = other.bitboard_array_ref();
        (0..12).all(|i| *my_bb[i] == *other_bb[i])
    }
}

impl Eq for Board {}

impl PartialEq for Position {
    fn eq(&self, other: &Self) -> bool {
        self.board == other.board
            && self.enpassant == other.enpassant
            && self.halfmove_clock == other.halfmove_clock
            && self.fullmove_clock == other.fullmove_clock
            && self.castling == other.castling
            && self.turn == other.turn
    }
}

impl Eq for Position {}

impl Hash for PositionCore {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_u64(self.zobrist());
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
                if let Some(piece) = self.piece_list[square as usize] {
                    let letter = piece.to_letter();
                    match piece.side() {
                        Side::White => {
                            rank_squares.push(highlight_white!("{}", letter));
                        }
                        Side::Black => {
                            rank_squares.push(highlight_black!("{}", letter));
                        }
                    }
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
        let normalized = algebraic.to_lowercase();
        if normalized.len() != 2 {
            bail!(
                "improper length for algebraic notation {}",
                normalized.len()
            )
        }
        let file_s = &normalized[0..1];
        let rank_s = &normalized[1..2];
        let file = match file_s {
            "a" => 0,
            "b" => 1,
            "c" => 2,
            "d" => 3,
            "e" => 4,
            "f" => 5,
            "g" => 6,
            "h" => 7,
            _ => bail!("{file_s} is not a valid file"),
        };
        let rank = match rank_s {
            "1" => 0,
            "2" => 1,
            "3" => 2,
            "4" => 3,
            "5" => 4,
            "6" => 5,
            "7" => 6,
            "8" => 7,
            _ => bail!("{rank_s} is not a valid rank"),
        };
        Ok(Square::new(rank, file))
    }

    pub fn to_algebraic(self) -> String {
        format!(
            "{}{}",
            FILE_NAMES[self.file() as usize],
            RANK_NAMES[self.rank() as usize]
        )
    }
}

impl Side {
    pub fn flip(self) -> Self {
        match self {
            Side::White => Side::Black,
            Side::Black => Side::White,
        }
    }
}

impl MoveKind {
    pub fn is_capture(&self) -> bool {
        matches!(
            self,
            MoveKind::Capture
                | MoveKind::CapturePromoBishop
                | MoveKind::CapturePromoKnight
                | MoveKind::CapturePromoRook
                | MoveKind::CapturePromoQueen
                | MoveKind::EnPassant
        )
    }

    pub fn is_promotion(&self) -> bool {
        matches!(
            self,
            MoveKind::PromoRook
                | MoveKind::PromoKnight
                | MoveKind::PromoBishop
                | MoveKind::PromoQueen
                | MoveKind::CapturePromoRook
                | MoveKind::CapturePromoKnight
                | MoveKind::CapturePromoBishop
                | MoveKind::CapturePromoQueen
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

    pub fn to_letter(self) -> String {
        match self {
            PieceKind::WPawn | PieceKind::BPawn => "P".to_string(),
            PieceKind::WRook | PieceKind::BRook => "R".to_string(),
            PieceKind::WKnight | PieceKind::BKnight => "N".to_string(),
            PieceKind::WBishop | PieceKind::BBishop => "B".to_string(),
            PieceKind::WQueen | PieceKind::BQueen => "Q".to_string(),
            PieceKind::WKing | PieceKind::BKing => "K".to_string(),
        }
    }

    pub fn to_fen_letter(self) -> String {
        match self {
            PieceKind::WPawn => "P".to_string(),
            PieceKind::WRook => "R".to_string(),
            PieceKind::WKnight => "N".to_string(),
            PieceKind::WBishop => "B".to_string(),
            PieceKind::WQueen => "Q".to_string(),
            PieceKind::WKing => "K".to_string(),

            PieceKind::BPawn => "p".to_string(),
            PieceKind::BRook => "r".to_string(),
            PieceKind::BKnight => "n".to_string(),
            PieceKind::BBishop => "b".to_string(),
            PieceKind::BQueen => "q".to_string(),
            PieceKind::BKing => "k".to_string(),
        }
    }

    pub fn material_value(self) -> f32 {
        match self {
            PieceKind::WPawn => 1f32,
            PieceKind::WRook => 5f32,
            PieceKind::WKnight => 3f32,
            PieceKind::WBishop => 3f32,
            PieceKind::WQueen => 9f32,
            PieceKind::WKing => 0f32,
            PieceKind::BPawn => -1f32,
            PieceKind::BRook => -5f32,
            PieceKind::BKnight => -3f32,
            PieceKind::BBishop => -3f32,
            PieceKind::BQueen => -9f32,
            PieceKind::BKing => -0f32,
        }
    }
}

impl Move {
    pub fn to_uci(self) -> String {
        let promo = match self.kind() {
            MoveKind::PromoBishop | MoveKind::CapturePromoBishop => "b",
            MoveKind::PromoKnight | MoveKind::CapturePromoKnight => "n",
            MoveKind::PromoRook | MoveKind::CapturePromoRook => "r",
            MoveKind::PromoQueen | MoveKind::CapturePromoQueen => "q",
            _ => "",
        };
        self.from().to_algebraic() + &self.to().to_algebraic() + promo
    }
}

impl BitBoard {
    pub const fn new(data: u64) -> Self {
        Self { data }
    }

    pub const ZEROS: Self = Self { data: 0 };
    pub const ONES: Self = Self { data: u64::MAX };
    pub const WKCASTLE_SQ: Self = Self::ZEROS
        .with(Square::E1)
        .with(Square::F1)
        .with(Square::G1);
    pub const WQCASTLE_SQ: Self = Self::ZEROS
        .with(Square::E1)
        .with(Square::D1)
        .with(Square::C1);
    pub const BKCASTLE_SQ: Self = Self::ZEROS
        .with(Square::E8)
        .with(Square::F8)
        .with(Square::G8);
    pub const BQCASTLE_SQ: Self = Self::ZEROS
        .with(Square::E8)
        .with(Square::D8)
        .with(Square::C8);

    pub const fn with(self, sq: Square) -> Self {
        Self {
            data: self.data | (1 << sq as usize),
        }
    }

    pub fn get_bit<T: Into<u8> + Copy>(&self, idx: T) -> u8 {
        ((self.data >> idx.into()) & 1) as u8
    }

    pub fn active_squares_iter(&self) -> impl Iterator<Item = Square> {
        (0..64)
            .filter(|pos| (self.data & (1 << pos)) > 0)
            .map(Square::from)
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
    fn bitboard_array(&self) -> [BitBoard; 12] {
        [
            self.w_pawns,
            self.w_rooks,
            self.w_knights,
            self.w_bishops,
            self.w_queen,
            self.w_king,
            self.b_pawns,
            self.b_rooks,
            self.b_knights,
            self.b_bishops,
            self.b_queen,
            self.b_king,
        ]
    }

    fn bitboard_array_ref(&self) -> [&BitBoard; 12] {
        [
            &self.w_pawns,
            &self.w_rooks,
            &self.w_knights,
            &self.w_bishops,
            &self.w_queen,
            &self.w_king,
            &self.b_pawns,
            &self.b_rooks,
            &self.b_knights,
            &self.b_bishops,
            &self.b_queen,
            &self.b_king,
        ]
    }

    fn all_whites(&self) -> BitBoard {
        self.w_pawns | self.w_rooks | self.w_knights | self.w_bishops | self.w_queen | self.w_king
    }

    fn all_blacks(&self) -> BitBoard {
        self.b_pawns | self.b_rooks | self.b_knights | self.b_bishops | self.b_queen | self.b_king
    }

    fn all_pieces(&self) -> BitBoard {
        self.all_whites() | self.all_blacks()
    }

    pub fn piece_list_ref(&self) -> &[Option<PieceKind>] {
        &self.piece_list
    }

    fn piece_at(&self, sq: Square) -> Option<PieceKind> {
        self.piece_list[sq as usize]
    }

    fn get_attack_board(&self, side: Side, relevant_squares: Option<BitBoard>) -> BitBoard {
        let mut attack_board = BitBoard::ZEROS;
        let all_pieces = self.all_pieces();

        let mask = if let Some(board) = relevant_squares {
            board
                .active_squares_iter()
                .map(|sq| {
                    ROOK_RAYS[sq as usize]
                        | BISHOP_RAYS[sq as usize]
                        | KING_ATTACKS[sq as usize]
                        | KNIGHT_ATTACKS[sq as usize]
                })
                .reduce(|acc, e| acc | e)
                .unwrap_or(BitBoard::ONES)
        } else {
            BitBoard::ONES
        };

        // pawn attacks
        let enemy_pawns: &BitBoard = match side {
            Side::White => &(self.w_pawns & mask),
            Side::Black => &(self.b_pawns & mask),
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
            Side::White => &(self.w_knights & mask),
            Side::Black => &(self.b_knights & mask),
        };
        for knight_pos in enemy_knights.active_squares_iter() {
            attack_board |= KNIGHT_ATTACKS[knight_pos as usize];
        }

        // horizontal attacks
        let enemy_rook_queens: &BitBoard = match side {
            Side::White => &((self.w_rooks | self.w_queen) & mask),
            Side::Black => &((self.b_rooks | self.b_queen) & mask),
        };
        for rook_pos in enemy_rook_queens.active_squares_iter() {
            let mask = ROOK_BLOCKER_MASKS[rook_pos as usize];
            let blockers = all_pieces & mask;
            let blocker_idx = calc_blocker_key(&mask, &blockers);
            attack_board |= ROOK_ATTACKS[rook_pos as usize][blocker_idx];
        }

        // diagonal attacks
        let enemy_bishop_queens: &BitBoard = match side {
            Side::White => &((self.w_bishops | self.w_queen) & mask),
            Side::Black => &((self.b_bishops | self.b_queen) & mask),
        };
        for bishop_pos in enemy_bishop_queens.active_squares_iter() {
            let mask = BISHOP_BLOCKER_MASKS[bishop_pos as usize];
            let blockers = all_pieces & mask;
            let blocker_idx = calc_blocker_key(&mask, &blockers);
            attack_board |= BISHOP_ATTACKS[bishop_pos as usize][blocker_idx];
        }

        // King attacks
        let enemey_king = match side {
            Side::White => &(self.w_king & mask),
            Side::Black => &(self.b_king & mask),
        };
        for king_pos in enemey_king.active_squares_iter() {
            attack_board |= KING_ATTACKS[king_pos as usize];
        }

        attack_board
    }

    fn is_in_check(&self, side: Side) -> bool {
        let active_king: &BitBoard = match side {
            Side::White => &self.w_king,
            Side::Black => &self.b_king,
        };
        let enemy_attacks = match side {
            Side::White => self.get_attack_board(Side::Black, Some(*active_king)),
            Side::Black => self.get_attack_board(Side::White, Some(*active_king)),
        };
        (*active_king & enemy_attacks).data > 0
    }

    fn bitboard_from_piece(&mut self, piece: PieceKind) -> &mut BitBoard {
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

    fn pop_piece(&mut self, sq: Square) -> Option<PieceKind> {
        let popped = self.piece_list[sq as usize];
        self.piece_list[sq as usize] = None;
        if let Some(piece) = popped {
            let to_update: &mut BitBoard = self.bitboard_from_piece(piece);
            *to_update &= !BitBoard::ZEROS.with(sq);
        }
        popped
    }

    fn upsert_piece(&mut self, piece: PieceKind, sq: Square) {
        self.pop_piece(sq);
        let to_update: &mut BitBoard = self.bitboard_from_piece(piece);
        *to_update |= BitBoard::ZEROS.with(sq);
        self.piece_list[sq as usize] = Some(piece);
    }

    // physically moves the piece at `from` into `to`
    // panics if `from` is empty, replaces any piece at `to`
    fn move_piece(&mut self, from: Square, to: Square) {
        let popped = self.pop_piece(from).unwrap();
        self.upsert_piece(popped, to);
    }

    fn apply_move(&mut self, mv: Move) {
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

    fn with_move(mut self, mv: Move) -> Self {
        self.apply_move(mv);
        self
    }
}

macro_rules! setters {
    ($ty:ty { $($field:ident : $t:ty),* $(,)? }) => {
        impl $ty {
            $(
                pub fn $field(mut self, v: impl Into<$t>) -> Self {
                    self.$field = v.into();
                    self
                }
            )*
        }
    };
}

setters!(BoardBuilder {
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
});

impl BoardBuilder {
    fn new() -> Self {
        BoardBuilder {
            w_pawns: BitBoard::ZEROS,
            w_rooks: BitBoard::ZEROS,
            w_knights: BitBoard::ZEROS,
            w_bishops: BitBoard::ZEROS,
            w_queen: BitBoard::ZEROS,
            w_king: BitBoard::ZEROS,
            b_pawns: BitBoard::ZEROS,
            b_rooks: BitBoard::ZEROS,
            b_knights: BitBoard::ZEROS,
            b_bishops: BitBoard::ZEROS,
            b_queen: BitBoard::ZEROS,
            b_king: BitBoard::ZEROS,
        }
    }

    fn build(self) -> Board {
        let mut piece_list = [None; 64];
        for pos in self.w_pawns.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::WPawn);
        }
        for pos in self.w_rooks.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::WRook);
        }
        for pos in self.w_knights.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::WKnight);
        }
        for pos in self.w_bishops.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::WBishop);
        }
        for pos in self.w_queen.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::WQueen);
        }
        for pos in self.w_king.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::WKing);
        }
        for pos in self.b_pawns.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::BPawn);
        }
        for pos in self.b_rooks.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::BRook);
        }
        for pos in self.b_knights.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::BKnight);
        }
        for pos in self.b_bishops.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::BBishop);
        }
        for pos in self.b_queen.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::BQueen);
        }
        for pos in self.b_king.active_squares_iter() {
            piece_list[pos as usize] = Some(PieceKind::BKing);
        }

        Board {
            w_pawns: self.w_pawns,
            w_rooks: self.w_rooks,
            w_knights: self.w_knights,
            w_bishops: self.w_bishops,
            w_queen: self.w_queen,
            w_king: self.w_king,
            b_pawns: self.b_pawns,
            b_rooks: self.b_rooks,
            b_knights: self.b_knights,
            b_bishops: self.b_bishops,
            b_queen: self.b_queen,
            b_king: self.b_king,
            piece_list,
        }
    }
}

impl PositionCore {
    pub fn zobrist(&self) -> u64 {
        let mut hash: u64 = 0;
        for (i, board) in self.boards.iter().enumerate() {
            for sq in board.active_squares_iter() {
                hash ^= zobrist_piece_square(i, sq as usize);
            }
        }
        if self.turn == Side::Black {
            hash ^= zobrist_black_to_move();
        }

        if self.castling & 0b1000 > 0 {
            hash ^= zobrist_wkcastle();
        }
        if self.castling & 0b0100 > 0 {
            hash ^= zobrist_wqcastle();
        }
        if self.castling & 0b0010 > 0 {
            hash ^= zobrist_bkcastle();
        }
        if self.castling & 0b0001 > 0 {
            hash ^= zobrist_bqcastle();
        }

        if let Some(file) = self.ep_file {
            hash ^= zobrist_ep_file(file);
        }
        hash
    }
}

impl Position {
    pub fn new(
        board: Board,
        turn: Side,
        castling: u8,
        enpassant: Option<Square>,
        halfmove_clock: u8,
        fullmove_clock: u32,
    ) -> Self {
        let core = PositionCore {
            boards: board.bitboard_array(),
            turn,
            ep_file: enpassant.map(|sq| sq.file()),
            castling,
        };
        let mut repetition = HashMap::new();
        repetition.insert(core, 1);

        Self {
            board,
            enpassant,
            halfmove_clock,
            fullmove_clock,
            castling,
            turn,
            legal_moves: OnceLock::new(),
            unmake_hint_stack: vec![],
            repetition,
            has_threefold: false,
        }
    }

    pub fn init() -> Self {
        let board = BoardBuilder::new()
            .w_pawns(BitBoard::from(0xFFu64 << Square::A2 as usize))
            .w_rooks(BitBoard::ZEROS.with(Square::A1).with(Square::H1))
            .w_knights(BitBoard::ZEROS.with(Square::B1).with(Square::G1))
            .w_bishops(BitBoard::ZEROS.with(Square::C1).with(Square::F1))
            .w_queen(BitBoard::ZEROS.with(Square::D1))
            .w_king(BitBoard::ZEROS.with(Square::E1))
            .b_pawns(BitBoard::from(0xFFu64 << Square::A7 as usize))
            .b_rooks(BitBoard::ZEROS.with(Square::A8).with(Square::H8))
            .b_knights(BitBoard::ZEROS.with(Square::B8).with(Square::G8))
            .b_bishops(BitBoard::ZEROS.with(Square::C8).with(Square::F8))
            .b_queen(BitBoard::ZEROS.with(Square::D8))
            .b_king(BitBoard::ZEROS.with(Square::E8))
            .build();

        Self::new(board, Side::White, 0b1111, None, 0, 1)
    }

    pub fn turn(&self) -> Side {
        self.turn
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn castling(&self) -> u8 {
        self.castling
    }

    pub fn halfmove_clock(&self) -> u8 {
        self.halfmove_clock
    }

    pub fn fullmove_clock(&self) -> u32 {
        self.fullmove_clock
    }

    pub fn from_fen(fen: &str) -> Result<Self> {
        let fen_parts: Vec<&str> = fen.split_whitespace().collect();
        if fen_parts.len() < 4 {
            bail!("fen string contains {} fields, at least 4", fen_parts.len());
        }
        let piece_data = fen_parts[0].split('/');
        if piece_data.count() != 8 {
            bail!("piece placement has incorrect # of ranks")
        }

        // board & pieces
        let mut bb = BoardBuilder::new();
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
                    'P' => &mut bb.w_pawns,
                    'R' => &mut bb.w_rooks,
                    'N' => &mut bb.w_knights,
                    'B' => &mut bb.w_bishops,
                    'Q' => &mut bb.w_queen,
                    'K' => &mut bb.w_king,
                    'p' => &mut bb.b_pawns,
                    'r' => &mut bb.b_rooks,
                    'n' => &mut bb.b_knights,
                    'b' => &mut bb.b_bishops,
                    'q' => &mut bb.b_queen,
                    'k' => &mut bb.b_king,
                    _ => bail!("'{c}' is not a known piece"),
                };
                *target_board = target_board.with(Square::new(rank, file));
                file += 1;
            }
            if file != 8 {
                bail!("rank {} has insufficient squares", rank + 1)
            }
        }
        let board = bb.build();

        // turn
        let turn = match fen_parts[1] {
            "w" | "W" => Side::White,
            "b" | "B" => Side::Black,
            _ => bail!("'{}' is not a known side", fen_parts[1]),
        };

        // castling
        let mut castling = 0;
        if fen_parts[2] != "-" {
            for c in fen_parts[2].chars() {
                match c {
                    'K' => castling |= 0b1000,
                    'Q' => castling |= 0b0100,
                    'k' => castling |= 0b0010,
                    'q' => castling |= 0b0001,
                    _ => bail!("'{c}' is not a known castling option"),
                };
            }
        }

        // ep
        let enpassant = match fen_parts[3] {
            "-" => None,
            _ => {
                let ep_sq =
                    Square::from_algebraic(fen_parts[3]).context("parsing en passant sq")?;
                Some(ep_sq)
            }
        };

        // clocks
        let halfmove_clock: u8 = match fen_parts.get(4) {
            Some(&s) => str::parse(s).map_err(|e| anyhow!("cannot parse {s} as halfmove: {e}"))?,
            None => 0,
        };
        let fullmove_clock: u32 = match fen_parts.get(5) {
            Some(&s) => str::parse(s).map_err(|e| anyhow!("cannot parse {s} as fullmove: {e}"))?,
            None => 0,
        };

        Ok(Self::new(
            board,
            turn,
            castling,
            enpassant,
            halfmove_clock,
            fullmove_clock,
        ))
    }

    pub fn as_fen(&self) -> String {
        let piece_list = self.board.piece_list;
        let mut fen_strings: [String; 6] = [const { String::new() }; 6];
        let mut pieces: [String; 8] = [const { String::new() }; 8];
        for rank in (RANK_1..=RANK_8).rev() {
            let idx = RANK_8 - rank;
            let mut space_counter = 0;
            for file in FILE_A..=FILE_H {
                match piece_list[Square::new(rank, file) as usize] {
                    Some(piece) => {
                        if space_counter > 0 {
                            pieces[idx as usize] += &space_counter.to_string();
                            space_counter = 0;
                        }
                        pieces[idx as usize] += &piece.to_fen_letter();
                    }
                    None => {
                        space_counter += 1;
                    }
                }
            }
            if space_counter > 0 {
                pieces[idx as usize] += &space_counter.to_string();
            }
        }
        fen_strings[0] = pieces.join("/");

        fen_strings[1] += match self.turn {
            Side::White => "w",
            Side::Black => "b",
        };

        let mut castling: String = String::new();
        fen_strings[2] += if self.castling > 0 {
            if self.castling & 0b1000 > 0 {
                castling += "K";
            }
            if self.castling & 0b0100 > 0 {
                castling += "Q";
            }
            if self.castling & 0b0010 > 0 {
                castling += "k";
            }
            if self.castling & 0b0001 > 0 {
                castling += "q";
            }
            &castling
        } else {
            "-"
        };

        let ep_string: String;
        fen_strings[3] += match self.enpassant {
            Some(ep_sq) => {
                ep_string = ep_sq.to_algebraic();
                &ep_string
            }
            None => "-",
        };

        fen_strings[4] += &self.halfmove_clock.to_string();

        fen_strings[5] += &self.fullmove_clock.to_string();

        fen_strings.join(" ")
    }

    fn as_core(&self) -> PositionCore {
        PositionCore {
            boards: self.board.bitboard_array(),
            turn: self.turn,
            ep_file: self.enpassant.map(|sq| sq.file()),
            castling: self.castling,
        }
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
                if attack_sq.rank() != RANK_1 && attack_sq.rank() != RANK_8 {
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
            let attack_board = ROOK_ATTACKS[from_sq as usize][blocker_idx] & !friendlies;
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
            let attack_board = BISHOP_ATTACKS[from_sq as usize][blocker_idx] & !friendlies;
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

    // checks if a pseudolegal move is legal
    fn is_pl_move_legal(&self, mv: Move) -> bool {
        let after_move_board = self.board.clone().with_move(mv);
        // generate attack board with min relevant sqs
        let active_king: BitBoard = match self.turn {
            Side::White => after_move_board.w_king,
            Side::Black => after_move_board.b_king,
        };
        let kcastle_squares: BitBoard = match self.turn {
            Side::White => BitBoard::WKCASTLE_SQ,
            Side::Black => BitBoard::BKCASTLE_SQ,
        };
        let qcastle_squares: BitBoard = match self.turn {
            Side::White => BitBoard::WQCASTLE_SQ,
            Side::Black => BitBoard::BQCASTLE_SQ,
        };
        let relevent_sqs = match mv.kind() {
            MoveKind::KingCastle => active_king | kcastle_squares,
            MoveKind::QueenCastle => active_king | qcastle_squares,
            _ => active_king,
        };
        let enemy_attacks = match self.turn {
            Side::White => after_move_board.get_attack_board(Side::Black, Some(relevent_sqs)),
            Side::Black => after_move_board.get_attack_board(Side::White, Some(relevent_sqs)),
        };

        (enemy_attacks & relevent_sqs).data == 0
    }

    pub fn gen_legal_moves(&self) -> Vec<Move> {
        self.gen_pseudo_legal_moves()
            .into_iter()
            .filter(|mv| self.is_pl_move_legal(*mv))
            .collect()
    }

    pub fn legal_moves(&self) -> &[Move] {
        self.legal_moves.get_or_init(|| self.gen_legal_moves())
    }

    pub fn make_move(&mut self, mv: Move) {
        // remember details for unmake
        let mut unmake_hint: UnmakeHint = UnmakeHint {
            captured: None,
            kind: mv.kind(),
            enpassant: self.enpassant,
            halfmove_clock: self.halfmove_clock,
            castling: self.castling,
        };
        if mv.kind() == MoveKind::EnPassant {
            unmake_hint.captured = Some(match self.turn {
                Side::White => PieceKind::BPawn,
                Side::Black => PieceKind::WPawn,
            });
        } else if mv.kind().is_capture() {
            unmake_hint.captured = Some(self.board.piece_at(mv.to()).unwrap());
        }
        self.unmake_hint_stack.push(unmake_hint);
        // set en passant
        if mv.kind() == MoveKind::PawnDoublePush {
            let ep_rank = match self.turn {
                Side::White => mv.from().rank() + 1,
                Side::Black => mv.from().rank() - 1,
            };
            self.enpassant = Some(Square::new(ep_rank, mv.from.file()));
        } else {
            self.enpassant = None;
        }
        // update castling
        if (self.castling & 0b1000) > 0
            && (mv.from() == Square::E1 || mv.from() == Square::H1 || mv.to() == Square::H1)
        {
            self.castling &= !0b1000;
        }
        if (self.castling & 0b0100) > 0
            && (mv.from() == Square::E1 || mv.from() == Square::A1 || mv.to() == Square::A1)
        {
            self.castling &= !0b0100;
        }
        if (self.castling & 0b0010) > 0
            && (mv.from() == Square::E8 || mv.from() == Square::H8 || mv.to() == Square::H8)
        {
            self.castling &= !0b0010;
        }
        if (self.castling & 0b0001) > 0
            && (mv.from() == Square::E8 || mv.from() == Square::A8 || mv.to() == Square::A8)
        {
            self.castling &= !0b0001;
        }

        // update other state
        let is_pawn_move = match self.board.piece_at(mv.from()) {
            Some(piece) => piece == PieceKind::WPawn || piece == PieceKind::BPawn,
            None => false,
        };
        // halfmove clock
        if mv.kind().is_capture() || is_pawn_move {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }
        if self.turn == Side::Black {
            self.fullmove_clock += 1;
        }

        self.turn = self.turn.flip();

        self.board.apply_move(mv);

        // log new state
        let core = self.as_core();
        self.repetition.entry(core).or_insert(0);
        *self.repetition.get_mut(&core).unwrap() += 1;
        self.has_threefold = *self.repetition.get(&core).unwrap() >= 3;
        self.legal_moves = OnceLock::new();
    }

    pub fn unmake_move(&mut self, mv: Move) {
        let unmake_hint = self.unmake_hint_stack.pop().unwrap();
        *self.repetition.get_mut(&self.as_core()).unwrap() -= 1;
        // handle piece movement:
        match unmake_hint.kind {
            MoveKind::KingCastle => {
                let rank = mv.to().rank();
                self.board
                    .move_piece(Square::new(rank, FILE_G), Square::new(rank, FILE_E));
                self.board
                    .move_piece(Square::new(rank, FILE_F), Square::new(rank, FILE_H));
            }
            MoveKind::QueenCastle => {
                let rank = mv.to().rank();
                self.board
                    .move_piece(Square::new(rank, FILE_C), Square::new(rank, FILE_E));
                self.board
                    .move_piece(Square::new(rank, FILE_D), Square::new(rank, FILE_A));
            }
            _ => {
                self.board.move_piece(mv.to(), mv.from());
            }
        }
        // handle captures
        if let Some(piece) = unmake_hint.captured {
            match unmake_hint.kind {
                MoveKind::EnPassant => {
                    let sq = Square::new(mv.from().rank(), mv.to().file());
                    self.board.upsert_piece(piece, sq);
                }
                _ => {
                    self.board.upsert_piece(piece, mv.to());
                }
            }
        }
        // handle promotions
        match unmake_hint.kind {
            MoveKind::PromoBishop
            | MoveKind::CapturePromoBishop
            | MoveKind::PromoKnight
            | MoveKind::CapturePromoKnight
            | MoveKind::PromoRook
            | MoveKind::CapturePromoRook
            | MoveKind::PromoQueen
            | MoveKind::CapturePromoQueen => {
                let pawn = match self.turn {
                    Side::White => PieceKind::BPawn,
                    Side::Black => PieceKind::WPawn,
                };
                self.board.upsert_piece(pawn, mv.from());
            }
            _ => {}
        }
        // update state
        self.halfmove_clock = unmake_hint.halfmove_clock;
        self.enpassant = unmake_hint.enpassant;
        self.castling = unmake_hint.castling;
        if self.turn == Side::White {
            self.fullmove_clock -= 1;
        }
        self.turn = self.turn.flip();
        self.legal_moves = OnceLock::new();
    }

    pub fn make_uci_move(&mut self, uci_move: &str) -> Result<()> {
        let str_len = uci_move.len();
        if str_len != 4 && str_len != 5 {
            bail!("uci move str not the right length");
        }
        let from = Square::from_algebraic(&uci_move[..2])?;
        let to = Square::from_algebraic(&uci_move[2..4])?;
        let promo = uci_move.chars().nth(4);
        let promo_classes = match promo {
            Some('B' | 'b') => Some([MoveKind::PromoBishop, MoveKind::CapturePromoBishop]),
            Some('N' | 'n') => Some([MoveKind::PromoKnight, MoveKind::CapturePromoKnight]),
            Some('R' | 'r') => Some([MoveKind::PromoRook, MoveKind::CapturePromoRook]),
            Some('Q' | 'q') => Some([MoveKind::PromoQueen, MoveKind::CapturePromoQueen]),
            None => None,
            Some(c) => bail!("{c} is not a valid promotion"),
        };

        let mv = self
            .legal_moves()
            .iter()
            .find(|mv| {
                mv.from() == from
                    && mv.to() == to
                    && match promo_classes {
                        Some(class) => class.contains(&mv.kind()),
                        None => !mv.kind().is_promotion(),
                    }
            })
            .ok_or_else(|| anyhow!("invalid move"))?;

        self.make_move(*mv);
        Ok(())
    }

    pub fn outcome(&self) -> Outcome {
        let n_legal_moves = self.legal_moves().len();
        if n_legal_moves == 0 {
            return if self.board.is_in_check(self.turn) {
                match self.turn {
                    Side::White => Outcome::CheckmateBlack,
                    Side::Black => Outcome::CheckmateWhite,
                }
            } else {
                Outcome::Stalemate
            };
        }
        if self.halfmove_clock >= 100 {
            return Outcome::FiftyMovesDraw;
        }
        if self.has_threefold {
            return Outcome::RepetitionDraw;
        }
        // TODO: dead position draw
        Outcome::InProgress
    }
}

#[cfg(test)]
mod tests;
