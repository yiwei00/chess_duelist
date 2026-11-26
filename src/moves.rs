use crate::board::{BitBoard, Square};
use crate::lookup_tables::*;

#[derive(Clone, Copy)]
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
