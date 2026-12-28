use crate::board::*;
use std::cmp::Ordering;

type Heuristic = fn(&Position) -> f32;

pub type DefaultSearch = BasicSearch;

const DEFAULT_DEPTH: u32 = 5;
const DEFAULT_HEURISTIC: Heuristic = material_heuristic;

pub struct SearchInputBuilder {
    pub position: Position,
    pub max_depth: Option<u32>,
    pub heuristic: Option<Heuristic>,
}

pub struct SearchInput {
    pub position: Position,
    pub max_depth: u32,
    pub heuristic: Heuristic,
}

pub struct SearchOutput {
    pub best_move: Move,
    pub ponder_move: Option<Move>,
}

pub trait ChessSearch {
    fn search(input: SearchInput) -> Option<SearchOutput>;
}

impl SearchInputBuilder {
    pub fn new(positon: Position) -> Self {
        Self {
            position: positon,
            max_depth: None,
            heuristic: None,
        }
    }

    pub fn build(self) -> SearchInput {
        let max_depth = if let Some(d) = self.max_depth {
            if d != 0 { d } else { DEFAULT_DEPTH }
        } else {
            DEFAULT_DEPTH
        };
        SearchInput {
            position: self.position,
            max_depth,
            heuristic: self.heuristic.unwrap_or(DEFAULT_HEURISTIC),
        }
    }
}

pub fn order_moves(unordered_moves: Vec<Move>) -> Vec<Move> {
    let mut ordered_moves: Vec<Move> = unordered_moves;
    ordered_moves.sort_by(|left, right| Ordering::Equal);
    ordered_moves
}

fn material_heuristic(position: &Position) -> f32 {
    let mut value: f32 = 0f32;
    let pieces = position.board().piece_list_ref().iter().flatten();
    for piece in pieces {
        value += piece.material_value();
    }
    value
}

// heuristic smaller favors black, larger favors white
// heuristic should not return +/- inf
fn r_ab_negamax(position: &mut Position, depth: u32, a: f32, b: f32, heuristic: Heuristic) -> f32 {
    let mut alpha: f32 = a;
    let beta: f32 = b;

    let sign = match position.turn() {
        Side::White => 1f32,
        Side::Black => -1f32,
    };

    let normalize = |x| x / (1f32 + f32::abs(x));

    let outcome = position.outcome();
    if depth == 0 || outcome != Outcome::InProgress {
        return sign
            * match outcome {
                Outcome::CheckmateWhite => 1f32 + (depth as f32),
                Outcome::CheckmateBlack => -1f32 - (depth as f32),
                Outcome::Stalemate
                | Outcome::FiftyMovesDraw
                | Outcome::RepetitionDraw
                | Outcome::MaterialDraw => 0f32,
                Outcome::InProgress => normalize(heuristic(position)),
            };
    }
    let moves = position.legal_moves().to_vec();
    let sorted_moves = moves;
    let mut value = -f32::INFINITY;
    for mv in sorted_moves {
        position.make_move(mv);
        value = f32::max(
            value,
            -r_ab_negamax(position, depth - 1, -beta, -alpha, heuristic),
        );
        position.unmake_move(mv);

        alpha = f32::max(alpha, value);
        if alpha >= beta {
            break;
        }
    }
    value
}

pub struct BasicSearch {}

impl ChessSearch for BasicSearch {
    fn search(mut input: SearchInput) -> Option<SearchOutput> {
        if input.max_depth == 0 {
            return None;
        }

        let legal_moves = input.position.legal_moves().to_vec();
        let mut best_value: f32 = -f32::INFINITY;
        let mut best_move: Option<Move> = legal_moves.first().copied();
        for mv in legal_moves {
            input.position.make_move(mv);
            let value = -r_ab_negamax(
                &mut input.position,
                input.max_depth - 1,
                -f32::INFINITY,
                -best_value,
                input.heuristic,
            );
            input.position.unmake_move(mv);
            if value > best_value {
                best_value = value;
                best_move = Some(mv);
            }
        }

        best_move.map(|m| SearchOutput {
            best_move: m,
            ponder_move: None,
        })
    }
}
