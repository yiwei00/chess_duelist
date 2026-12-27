use std::assert_matches;

use crate::{board::STARTPOS_FEN, uci::*};

macro_rules! basic_uci_cmd_test {
    ($test_name:ident, $cmd:expr, $desired:expr) => {
        #[test]
        fn $test_name() {
            let mut parsed = UciCommand::parse($cmd).unwrap().unwrap();
            assert_eq!(parsed, $desired);
            let prefix_tokens = "abc 123 abc,123";
            parsed = UciCommand::parse(&format!("{} {} {}", prefix_tokens, $cmd, prefix_tokens))
                .unwrap()
                .unwrap();
            assert_eq!(parsed, $desired);
            parsed = UciCommand::parse(&format!("{} {} {}", prefix_tokens, "uci", $cmd))
                .unwrap()
                .unwrap();
            assert_eq!(parsed, UciCommand::Uci);
        }
    };
}

basic_uci_cmd_test!(test_uci_quit, "quit", UciCommand::Quit);
basic_uci_cmd_test!(test_uci_uci, "uci", UciCommand::Uci);
basic_uci_cmd_test!(test_uci_ucinewgame, "ucinewgame", UciCommand::UciNewGame);
basic_uci_cmd_test!(test_uci_isready, "isready", UciCommand::IsReady);
basic_uci_cmd_test!(test_uci_stop, "stop", UciCommand::Stop);
basic_uci_cmd_test!(test_uci_ponderhit, "ponderhit", UciCommand::PonderHit);

#[test]
fn test_bad_uci() {
    assert!(UciCommand::parse("").unwrap().is_none());
    assert!(UciCommand::parse(" ").unwrap().is_none());
    assert!(UciCommand::parse("abc def, ,uci, 1uci1").is_err());
}

#[test]
fn test_uci_setoption() {
    let cmd_core = "setoption name foo";
    let value_phrase = "value bar";
    let prefix_tokens = "a b abc 123  abcd,1234";
    let basic_cmd = String::from(cmd_core);
    let value_cmd = format!("{} {}", cmd_core, value_phrase);
    let basic_with_prefix = format!("{} {}", prefix_tokens, cmd_core);
    let value_with_prefix = format!("{} {} {}", prefix_tokens, cmd_core, value_phrase);

    let basic_parsed = UciCommand::parse(&basic_cmd).unwrap().unwrap();
    let value_parsed = UciCommand::parse(&value_cmd).unwrap().unwrap();
    let basic_w_prefix_parsed = UciCommand::parse(&basic_with_prefix).unwrap().unwrap();
    let value_w_prefix_parsed = UciCommand::parse(&value_with_prefix).unwrap().unwrap();

    let check_basic = |cmd: UciCommand| {
        assert_matches!(
            cmd,
            UciCommand::SetOption(UciOption { ref id, value: None }) if id == "foo"
        )
    };
    let check_value = |cmd: UciCommand| {
        assert_matches!(
            cmd,
            UciCommand::SetOption(UciOption { ref id, value: Some(ref val) })
                if id == "foo" && val == "bar"
        )
    };

    check_basic(basic_parsed);
    check_basic(basic_w_prefix_parsed);
    check_value(value_parsed);
    check_value(value_w_prefix_parsed);
}

#[test]
fn test_bad_uci_setoption() {
    let empty_args = String::from("setoption ");
    let duplicate_names = String::from("setoption name foo name bar");
    let duplicate_value = String::from("setoption name foo value a value b");
    let bad_args = String::from("setoption id foo val bar");

    assert!(UciCommand::parse(&empty_args).is_err());
    assert!(UciCommand::parse(&duplicate_names).is_err());
    assert!(UciCommand::parse(&duplicate_value).is_err());
    assert!(UciCommand::parse(&bad_args).is_err());
}

#[test]
fn test_uci_position() {
    let startpos = "startpos";
    let fen_str = "a b c d e f";
    let fen = "fen a b c d e f";
    let moves = ["foo", "bar", "boom"];

    let startpos_cmd = format!("position {}", startpos);
    let fen_cmd = format!("position {}", fen);
    let startpos_moves_cmd = format!("position {} moves {}", startpos, moves.join(" "));
    let fen_moves_cmd = format!("position {} moves {}", fen, moves.join(" "));

    let startpos_parsed = UciCommand::parse(&startpos_cmd).unwrap().unwrap();
    let fen_parsed = UciCommand::parse(&fen_cmd).unwrap().unwrap();
    let startpos_moves_parsed = UciCommand::parse(&startpos_moves_cmd).unwrap().unwrap();
    let fen_moves_parsed = UciCommand::parse(&fen_moves_cmd).unwrap().unwrap();

    let unwrap_position = |cmd: UciCommand| {
        if let UciCommand::Position(pos) = cmd {
            pos
        } else {
            panic!("position command did not parse as position");
        }
    };
    assert_eq!(unwrap_position(startpos_parsed).initial, STARTPOS_FEN);
    assert_eq!(unwrap_position(fen_parsed).initial, fen_str);

    let startpos_moves_pos = unwrap_position(startpos_moves_parsed);
    let fen_moves_pos = unwrap_position(fen_moves_parsed);

    assert_eq!(startpos_moves_pos.initial, STARTPOS_FEN);
    assert_eq!(startpos_moves_pos.moves.len(), moves.len());
    assert!(
        startpos_moves_pos
            .moves
            .iter()
            .zip(moves.iter())
            .all(|(a, b)| a == b)
    );

    assert_eq!(fen_moves_pos.initial, fen_str);
    assert_eq!(fen_moves_pos.moves.len(), moves.len());
    assert!(
        fen_moves_pos
            .moves
            .iter()
            .zip(moves.iter())
            .all(|(a, b)| a == b)
    );
}

#[test]
fn test_bad_uci_position() {
    let empty_args = String::from("position ");
    let no_moves_keyword = String::from("position startpos e2e4");
    let bad_args = String::from("position fenposition a b c d e f");

    assert!(UciCommand::parse(&empty_args).is_err());
    assert!(UciCommand::parse(&no_moves_keyword).is_err());
    assert!(UciCommand::parse(&bad_args).is_err());
}

#[test]
fn test_uci_go_u32_parsing() {
    let u32_subcmds = [
        "wtime",
        "btime",
        "winc",
        "binc",
        "movestogo",
        "depth",
        "nodes",
        "mate",
        "movetime",
    ];
    for subcmd in u32_subcmds {
        let nums = [0u32, 123u32, 1000u32, u32::MAX];
        for n in nums {
            let cmd = format!("go {} {}", subcmd, n);
            let parsed = UciCommand::parse(&cmd).unwrap().unwrap();
            let UciCommand::Go(go) = parsed else {
                panic!("go command parsed as wrong command type")
            };
            match subcmd {
                "wtime" => assert_eq!(go.wtime.unwrap(), n),
                "btime" => assert_eq!(go.btime.unwrap(), n),
                "winc" => assert_eq!(go.winc.unwrap(), n),
                "binc" => assert_eq!(go.binc.unwrap(), n),
                "movestogo" => assert_eq!(go.movestogo.unwrap(), n),
                "depth" => assert_eq!(go.depth.unwrap(), n),
                "nodes" => assert_eq!(go.nodes.unwrap(), n),
                "mate" => assert_eq!(go.mate.unwrap(), n),
                "movetime" => assert_eq!(go.movetime.unwrap(), n),
                _ => unreachable!("unreachable subcmd"),
            }
        }

        let bad_nums = [(-1i64).to_string(), (u64::MAX).to_string()];

        for n in bad_nums {
            let cmd = format!("go {} {}", subcmd, n);
            let parsed = UciCommand::parse(&cmd);
            assert!(parsed.is_err())
        }

        let incomplete = format!("go {}", subcmd);
        let parsed = UciCommand::parse(&incomplete);
        assert!(parsed.is_err())
    }
}

#[test]
fn test_uci_go_bool_parsing() {
    let bool_subcmds = ["infinite", "ponder"];
    for subcmd in bool_subcmds {
        let false_cmd = "go";
        let true_cmd = format!("go {}", subcmd);

        let false_parsed = UciCommand::parse(false_cmd).unwrap().unwrap();
        let true_parsed = UciCommand::parse(&true_cmd).unwrap().unwrap();

        let UciCommand::Go(false_go) = false_parsed else {
            panic!("go command parsed as wrong command type")
        };
        let UciCommand::Go(true_go) = true_parsed else {
            panic!("go command parsed as wrong command type")
        };

        match subcmd {
            "infinite" => {
                assert!(!false_go.is_inf);
                assert!(true_go.is_inf);
            }
            "ponder" => {
                assert!(!false_go.has_ponder);
                assert!(true_go.has_ponder);
            }
            _ => unreachable!("unreachable subcmd"),
        }
    }
}

#[test]
fn test_uci_go_searchmoves() {
    let moves = [
        "coogler",
        "cameron",
        "kubrick",
        "spielberg",
        "nolan",
        "scott",
    ];
    let cmd = format!("go searchmoves {}", moves.join(" "));
    let parsed = UciCommand::parse(&cmd).unwrap().unwrap();
    let UciCommand::Go(go) = parsed else {
        panic!("go command parsed as wrong command type")
    };
    let n_matches = moves
        .iter()
        .zip(go.searchmoves)
        .filter(|(l, r)| **l == r)
        .count();
    assert_eq!(n_matches, moves.len());

    let inc_parsed = UciCommand::parse("go searchmoves");
    assert!(inc_parsed.is_err())
}

#[test]
fn test_uci_go_multi() {
    let wtime: u32 = 3200;
    let btime: u32 = 3201;
    let searchmoves = [
        "coogler",
        "cameron",
        "kubrick",
        "spielberg",
        "nolan",
        "scott",
    ];
    let cmd = format!(
        "go ponder wtime {wtime} btime {btime} searchmoves {}",
        searchmoves.join(" ")
    );
    let parsed = UciCommand::parse(&cmd).unwrap().unwrap();
    let UciCommand::Go(go) = parsed else {
        panic!("go command parsed as wrong command type")
    };
    let n_matches = searchmoves
        .iter()
        .zip(go.searchmoves)
        .filter(|(l, r)| **l == r)
        .count();
    assert_eq!(n_matches, searchmoves.len());

    assert!(go.has_ponder);
    assert!(!go.is_inf);

    assert_eq!(go.wtime.unwrap(), wtime);
    assert_eq!(go.btime.unwrap(), btime);
}
