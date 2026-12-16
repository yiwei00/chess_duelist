use crate::board::*;
use std::{collections::HashMap, hash::Hash};

pub enum PerftNode {
    Traversal { mv: Option<Move>, depth: u8 },
    Backtrack(Move),
}

pub fn stack_perft(position: &Position, max_depth: u8) -> u64 {
    let mut active = position.clone();
    let mut recur_stack: Vec<PerftNode> = vec![PerftNode::Traversal {
        mv: None,
        depth: max_depth,
    }];
    let mut move_count = 0;
    while let Some(node) = recur_stack.pop() {
        if let PerftNode::Backtrack(mv) = node {
            active.unmake_move(mv);
            continue;
        }
        let PerftNode::Traversal {
            mv: cur_move,
            depth,
        } = node
        else {
            unreachable!()
        };

        if depth == 0 {
            move_count += 1;
            continue;
        }

        if let Some(mv) = cur_move {
            active.make_move(mv);
            recur_stack.push(PerftNode::Backtrack(mv));
        }
        for mv in active.gen_legal_moves() {
            recur_stack.push(PerftNode::Traversal {
                mv: Some(mv),
                depth: depth - 1,
            });
        }
    }
    move_count
}

pub fn perft(position: &Position, max_depth: u8) -> u64 {
    let mut active = position.clone();
    perft_r(&mut active, max_depth)
}

pub fn top_level_perft(position: &Position, max_depth: u8) -> HashMap<String, u64> {
    let mut active = position.clone();
    let mut top_perft_table: HashMap<String, u64> = HashMap::new();
    if max_depth == 0 {
        return top_perft_table;
    }
    for mv in active.gen_legal_moves() {
        active.make_move(mv);
        let res = perft_r(&mut active, max_depth - 1);
        top_perft_table.insert(mv.to_uci(), res);
        active.unmake_move(mv);
    }
    top_perft_table
}

fn perft_r(position: &mut Position, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut count = 0;
    let legal_moves = position.gen_legal_moves();
    for mv in legal_moves {
        position.make_move(mv);
        count += perft_r(position, depth - 1);
        position.unmake_move(mv);
    }
    count
}

#[cfg(test)]
#[path = "tests/perft_tests.rs"]
mod perft_tests;
