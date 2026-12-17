use crate::app::board::*;
use rand::{Rng, SeedableRng};
use std::time;
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;

pub enum Action {
    Move(Move),
    Surrender,
    OfferDraw,
    AcceptDraw,
}

pub trait Player {
    fn play(&mut self, position: &Position) -> Action;
}

struct RandomBot<R: Rng> {
    rng: R
}

impl<R: Rng> Player for RandomBot<R>  {
    fn play(&mut self, position: &Position) -> Action {
        let legal_moves = position.legal_moves().to_vec();
        let random_move = legal_moves.choose(&mut self.rng);
        if let Some(mv) = random_move {
            Action::Move(*mv)
        } else {
            Action::Surrender
        }
    }
}

impl RandomBot<StdRng> {
    fn new() -> Self {
        let time_seed = time::SystemTime::now()
            .duration_since(time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Self::from_u64_seed(time_seed)
    }

    fn from_u64_seed(seed: u64) -> Self {
        let rng = StdRng::seed_from_u64(seed);
        Self::with_rng(rng)
    }
}

impl<R: Rng> RandomBot<R> {
    fn with_rng(rng: R) -> Self {
        Self {rng}
    }
}

struct CLIPlayer{
    name: String
}

impl Player for CLIPlayer {
    fn play(&mut self, position: &Position) -> Action {
        Action::Surrender
    }
}
