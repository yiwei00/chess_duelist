use crate::board::*;

pub enum Action {
    Move(Move),
    Surrender,
    OfferDraw,
    AcceptDraw,
}

pub trait Agent {
    fn act(&self, position: &Position) -> Action;
}