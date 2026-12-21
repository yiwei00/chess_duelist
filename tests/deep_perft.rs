use cd::board::Position;
use cd::perft::perft;
use chess_duelist as cd;

fn max_depth() -> usize {
    std::env::var("PERFT_MAX_DEPTH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(usize::MAX)
}

fn check(name: &str, fen: &str, expected: &[u64]) {
    let position = Position::from_fen(fen).unwrap();
    let mut failures = Vec::new();
    for (i, &truth) in expected.iter().enumerate().take(max_depth()) {
        let depth = (i + 1) as u16;
        let measured = perft(&position, depth);
        println!("{name} d{depth}: {measured}");
        if measured != truth {
            failures.push(format!("{name} d{depth}: expected {truth}, got {measured}"));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

macro_rules! deep_perft {
    ($($test:ident: $fen:expr => [$($n:expr),+ $(,)?];)+) => {
        $(
            #[test]
            #[ignore = "deep perft"]
            fn $test() {
                check(stringify!($test), $fen, &[$($n),+]);
            }
        )+
    };
}

deep_perft! {
    startpos: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        => [20, 400, 8_902, 197_281, 4_865_609, 119_060_324];
    kiwipete: "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"
        => [48, 2_039, 97_862, 4_085_603, 193_690_690];
    wikipos3: "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1"
        => [14, 191, 2_812, 43_238, 674_624, 11_030_083];
    wikipos4: "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1"
        => [6, 264, 9_467, 422_333, 15_833_292];
    wikipos4_mirrored: "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1"
        => [6, 264, 9_467, 422_333, 15_833_292];
    wikipos5: "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8"
        => [44, 1_486, 62_379, 2_103_487, 89_941_194];
    wikipos6: "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10"
        => [46, 2_079, 89_890, 3_894_594, 164_075_551];
}
