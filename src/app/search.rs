use crate::app::board::*;
use std::cmp::Ordering;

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
fn r_ab_negamax(
    position: &mut Position,
    depth: u32,
    a: f32,
    b: f32,
    heuristic: &dyn Fn(&Position) -> f32,
) -> f32 {
    let mut alpha: f32 = a;
    let beta: f32 = b;

    let sign = match position.turn() {
        Side::White => 1f32,
        Side::Black => -1f32,
    };

    let outcome = position.outcome();
    if depth == 0 || outcome != Outcome::InProgress {
        return sign
            * match outcome {
                Outcome::CheckmateWhite => f32::INFINITY,
                Outcome::CheckmateBlack => -f32::INFINITY,
                Outcome::Stalemate
                | Outcome::FiftyMovesDraw
                | Outcome::RepetitionDraw
                | Outcome::MaterialDraw => 0f32,
                Outcome::InProgress => heuristic(position),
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

pub fn evaluate(position: &Position, max_depth: u32, heuristic: &dyn Fn(&Position) -> f32) -> f32 {
    let mut mut_pos = position.clone();
    r_ab_negamax(
        &mut mut_pos,
        max_depth,
        -f32::INFINITY,
        f32::INFINITY,
        heuristic,
    )
}
