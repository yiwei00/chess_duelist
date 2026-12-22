use crate::board::{Move, Position, STARTPOS_FEN};
use anyhow::{Result, bail};

#[derive(Debug, PartialEq)]
pub struct UciOption {
    id: String,
    value: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct UciPosition {
    initial: String,
    moves: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct UciGo {
    subcommand: String,
}

#[derive(Debug, PartialEq)]
pub enum UciCommand {
    Quit,
    Uci,
    UciNewGame,
    IsReady,
    SetOption(UciOption),
    Position(UciPosition),
    Go(UciGo),
    Stop,
    PonderHit,
}

impl UciOption {
    pub fn new(id: &str, value: Option<&str>) -> Self {
        Self {
            id: id.to_owned(),
            value: value.map(|s| s.to_owned()),
        }
    }

    fn from_tokens(tokens: &[&str]) -> Result<Self> {
        let mut id: Option<&str> = None;
        let mut value: Option<&str> = None;

        let mut mut_tokens = tokens.iter().as_slice();

        loop {
            match mut_tokens {
                [] => {
                    if id.is_none() {
                        bail!("setoption missing \"name\" param");
                    } else {
                        break;
                    }
                }
                ["name", name, rem @ ..] => {
                    if id.is_some() {
                        bail!("setoption can only set 1 option per command");
                    } else {
                        id = Some(*name)
                    }
                    mut_tokens = rem;
                }
                ["value", val_str, rem @ ..] => {
                    if value.is_some() {
                        bail!("setoption has duplicate value");
                    } else {
                        value = Some(*val_str)
                    }
                    mut_tokens = rem;
                }
                [unknown, ..] => {
                    bail!("unknown arguement for setoption '{unknown}'")
                }
            }
        }

        match id {
            Some(s) => Ok(UciOption::new(s, value)),
            None => bail!(""),
        }
    }
}

impl UciPosition {
    pub fn from_tokens(tokens: &[&str]) -> Result<Self> {
        match tokens {
            [] => {
                bail!("position missing arguments");
            }
            ["startpos", moves @ ..] => Ok(UciPosition {
                initial: STARTPOS_FEN.to_string(),
                moves: moves.iter().map(|s| s.to_string()).collect(),
            }),
            ["fen", rem @ ..] => {
                let (fen, moves) = rem.split_at(6);
                Ok(UciPosition {
                    initial: fen.join(" "),
                    moves: moves.iter().map(|s| s.to_string()).collect(),
                })
            }
            [other, ..] => {
                bail!("unknown command {other}")
            }
        }
    }
}

impl UciCommand {
    pub fn parse(s: &str) -> Result<Option<Self>> {
        // tokenize
        let tokens: Vec<&str> = s.split_whitespace().collect();

        if tokens.is_empty() {
            return Ok(None);
        }
        let mut tokens_mut = tokens.as_slice();
        loop {
            match tokens_mut {
                [] => {
                    bail!("no valid command found")
                }
                ["quit", ..] => return Ok(Some(UciCommand::Quit)),
                ["uci", ..] => return Ok(Some(UciCommand::Uci)),
                ["ucinewgame", ..] => return Ok(Some(UciCommand::UciNewGame)),
                ["isready", ..] => return Ok(Some(UciCommand::IsReady)),
                ["setoption", sub @ ..] => {
                    let uci_option = UciOption::from_tokens(sub)?;
                    return Ok(Some(UciCommand::SetOption(uci_option)));
                }
                ["position", sub @ ..] => {
                    let uci_position = UciPosition::from_tokens(sub)?;
                    return Ok(Some(UciCommand::Position(uci_position)));
                }
                ["go", sub @ ..] => {
                    unimplemented!()
                }
                ["stop", ..] => return Ok(Some(UciCommand::Stop)),
                ["ponderhit", ..] => return Ok(Some(UciCommand::PonderHit)),
                [_, r @ ..] => tokens_mut = r,
            }
        }
    }
}

#[cfg(test)]
mod tests;
