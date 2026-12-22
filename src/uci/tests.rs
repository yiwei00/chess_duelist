use std::assert_matches;

use anyhow::Error;

use crate::uci::*;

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
    let startpos_moves_cmd = format!("position {} {}", startpos, moves.join(" "));
    let fen_moves_cmd = format!("position {} {}", fen, moves.join(" "));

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
    let bad_args = String::from("position fenposition a b c d e f");

    assert!(UciCommand::parse(&empty_args).is_err());
    assert!(UciCommand::parse(&bad_args).is_err());
}
