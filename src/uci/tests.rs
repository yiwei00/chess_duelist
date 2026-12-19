use crate::uci::*;

macro_rules! basic_uci_cmd_test {
    ($test_name:ident, $cmd:expr, $desired:expr) => {
        #[test]
        fn $test_name() {
            let mut parsed = UciCommand::parse($cmd).unwrap().unwrap();
            assert_eq!(parsed, $desired);
            let bad_tokens = "abc 123 abc,123";
            parsed = UciCommand::parse(
                &format!("{} {} {}", bad_tokens, $cmd, bad_tokens)
            ).unwrap().unwrap();
            assert_eq!(parsed, $desired);
            parsed = UciCommand::parse(
                &format!("{} {} {}", bad_tokens, "uci", $cmd)
            ).unwrap().unwrap();
            assert_eq!(parsed, UciCommand::Uci);
        }
    };
}

basic_uci_cmd_test!(test_uci_cmd_quit, "quit", UciCommand::Quit);
basic_uci_cmd_test!(test_uci_cmd_uci, "uci", UciCommand::Uci);
basic_uci_cmd_test!(test_uci_cmd_ucinewgame, "ucinewgame", UciCommand::UciNewGame);
basic_uci_cmd_test!(test_uci_cmd_isready, "isready", UciCommand::IsReady);
basic_uci_cmd_test!(test_uci_cmd_stop, "stop", UciCommand::Stop);
basic_uci_cmd_test!(test_uci_cmd_ponderhit, "ponderhit", UciCommand::PonderHit);