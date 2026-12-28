use crate::board::STARTPOS_FEN;
use anyhow::{Result, anyhow, bail};

pub const NULLMOVE: &str = "0000";

#[derive(Debug, PartialEq)]
pub struct UciOption {
    pub id: String,
    pub value: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct UciPosition {
    pub initial: String,
    pub moves: Vec<String>,
}

#[derive(Debug, PartialEq, Default)]
pub struct UciGo {
    pub searchmoves: Vec<String>,
    pub has_ponder: bool,
    pub wtime: Option<u32>,
    pub btime: Option<u32>,
    pub winc: Option<u32>,
    pub binc: Option<u32>,
    pub movestogo: Option<u32>,
    pub depth: Option<u32>,
    pub nodes: Option<u32>,
    pub mate: Option<u32>,
    pub movetime: Option<u32>,
    pub is_inf: bool,
}

#[derive(Debug, PartialEq)]
pub enum UciCommand {
    Quit,
    Uci,
    UciNewGame,
    IsReady,
    SetOption(UciOption),
    Position(UciPosition),
    Go(Box<UciGo>),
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
        let (initial, moves_tokens) = match tokens {
            [] => {
                bail!("position missing arguments");
            }
            ["startpos", rem @ ..] => (STARTPOS_FEN.to_string(), rem),
            ["fen", rem @ ..] => {
                let (fen, moves): (&[&str], &[&str]) = match rem.iter().position(|&t| t == "moves")
                {
                    Some(i) => (&rem[..i], &rem[i..]),
                    None => (rem, &[]),
                };
                (fen.join(" "), moves)
            }
            [other, ..] => {
                bail!("unknown command {other}")
            }
        };

        let moves = if let ["moves", rem @ ..] = moves_tokens {
            rem.iter().map(|s| s.to_string()).collect()
        } else if moves_tokens.is_empty() {
            vec![]
        } else {
            bail!("position unrecognized subcommand {}", moves_tokens[0]);
        };

        Ok(UciPosition { initial, moves })
    }
}

enum UciGoParserState {
    Base,
    SearchMoves,
    WTime,
    BTime,
    WInc,
    BInc,
    MovesToGo,
    Depth,
    Nodes,
    Mate,
    MoveTime,
}

impl UciGo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_tokens(tokens: &[&str]) -> Result<Self> {
        use UciGoParserState::*;
        let mut go = Self::new();
        let mut state = Base;
        let mut searchmoves_is_empty = true;
        let mut i = 0;
        while let Some(&tok) = tokens.get(i) {
            match state {
                Base => {
                    state = match tok {
                        "searchmoves" => SearchMoves,
                        "ponder" => {
                            go.has_ponder = true;
                            Base
                        }
                        "wtime" => WTime,
                        "btime" => BTime,
                        "winc" => WInc,
                        "binc" => BInc,
                        "movestogo" => MovesToGo,
                        "depth" => Depth,
                        "nodes" => Nodes,
                        "mate" => Mate,
                        "movetime" => MoveTime,
                        "infinite" => {
                            go.is_inf = true;
                            Base
                        }
                        _ => bail!("go has unkown subcommand '{tok}'"),
                    }
                }
                SearchMoves => {
                    searchmoves_is_empty = false;
                    go.searchmoves.push(tok.to_owned());
                }
                WTime | BTime | WInc | BInc | MovesToGo | Depth | Nodes | Mate | MoveTime => {
                    let val: u32 = tok
                        .parse()
                        .map_err(|e| anyhow!("cannot parse {tok} as u32: {e}"))?;
                    match state {
                        WTime => {
                            go.wtime = Some(val);
                        }
                        BTime => {
                            go.btime = Some(val);
                        }
                        WInc => {
                            go.winc = Some(val);
                        }
                        BInc => {
                            go.binc = Some(val);
                        }
                        MovesToGo => {
                            go.movestogo = Some(val);
                        }
                        Depth => {
                            go.depth = Some(val);
                        }
                        Nodes => {
                            go.nodes = Some(val);
                        }
                        Mate => {
                            go.mate = Some(val);
                        }
                        MoveTime => {
                            go.movetime = Some(val);
                        }
                        _ => unreachable!(),
                    }
                    state = Base;
                }
            }
            i += 1;
        }
        if (matches!(state, SearchMoves) && searchmoves_is_empty)
            || !matches!(state, Base | SearchMoves)
        {
            bail!("go command has incomplete argument")
        }
        Ok(go)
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
                    return Ok(Some(UciCommand::Go(Box::new(UciGo::from_tokens(sub)?))));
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
