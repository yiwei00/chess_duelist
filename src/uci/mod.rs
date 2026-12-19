use crate::board::Move;
use anyhow::{Result, bail};

#[derive(Debug, PartialEq)]
pub struct UciOption {
    id: String,
    value: String,
}

#[derive(Debug, PartialEq)]
pub enum UciPosition {
    Startpos,
    Fen(String),
}

#[derive(Debug, PartialEq)]
pub struct UciGo {
    subcommand: String
}

#[derive(Debug, PartialEq)]
pub enum UciCommand {
    Quit,
    Uci,
    UciNewGame,
    IsReady,
    SetOption(UciOption),
    Position{
        initial: UciPosition,
        moves: Vec<Move>,
    },
    Go(UciGo),
    Stop,
    PonderHit,
}

impl UciOption {
    fn from_tokens(tokens: &[&str]) -> Result<Option<Self>> {
        Ok(None)
    }
}

impl UciCommand {
    pub fn parse(s: &str) -> Result<Option<Self>> {
        // tokenize
        let tokens: Vec<&str> = s.split(char::is_whitespace).collect();
        if tokens.is_empty() {
            return Ok(None);
        }
        let mut tokens_mut = tokens.as_slice();
        loop {
            match tokens_mut{
                [] => {
                    bail!("no valid command found")
                },
                ["quit", ..] => return Ok(Some(UciCommand::Quit)),
                ["uci", ..] => return Ok(Some(UciCommand::Uci)),
                ["ucinewgame", ..] => return Ok(Some(UciCommand::UciNewGame)),
                ["isready", ..] => return Ok(Some(UciCommand::IsReady)),
                ["setoption", sub @ ..] => {
                    let uci_option_option = UciOption::from_tokens(sub)?;
                    return match uci_option_option {
                        Some(uci_option) => Ok(Some(UciCommand::SetOption(uci_option))),
                        None => Ok(None)
                    }
                },
                ["position", pos, moves @ ..] => {
                    unimplemented!()
                },
                ["go", sub @ ..] => {
                    unimplemented!()
                }
                ["stop", ..] => return Ok(Some(UciCommand::Stop)),
                ["ponderhit", ..] => return Ok(Some(UciCommand::PonderHit)),
                [_, r @ ..] => {tokens_mut = r},
            }
        }
    }
}

#[cfg(test)]
mod tests;
