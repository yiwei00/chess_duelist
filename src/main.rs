mod board;
mod perft;
mod zobrist;
mod search;
mod game;
// lookup table is generated via script, skip when formatting
#[rustfmt::skip]
mod lookup_tables;

use anyhow::{Context, Result};
use board::*;
use clap::Parser;
use perft::top_level_perft;
use zobrist::init_zobrist;

/// runs perft
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// optional starting position in FEN
    #[arg(short, long)]
    fen: Option<String>,

    /// depth to run perft
    #[arg(short, long)]
    depth: u8,

    /// sequence of starting moves
    #[arg(short, long, value_delimiter = ' ', num_args = 1..)]
    moves: Option<Vec<String>>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    init_zobrist(0xFADEDBADD1E);

    let mut position = if let Some(fen) = args.fen {
        Position::from_fen(&fen).context("Invalid fen")?
    } else {
        Position::init()
    };
    if let Some(moves) = args.moves {
        for uci_mv in moves {
            position
                .make_uci_move(&uci_mv)
                .context(format!("bad move: {uci_mv}"))?;
        }
    }
    let perft_res = top_level_perft(&position, args.depth);
    for (mv, n) in perft_res.iter() {
        println!("{mv} {n}");
    }
    let total = if perft_res.is_empty() {
        1
    } else {
        perft_res.values().sum::<u64>()
    };
    println!();
    println!("{}", total);
    Ok(())
}
