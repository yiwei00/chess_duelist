use anyhow::{Context, Result};
use cd::{
    board::Position,
    search::{BasicSearch, ChessSearch, SearchInputBuilder},
    uci::{NULLMOVE, UciCommand},
};
use chess_duelist as cd;
use std::{
    collections::HashMap,
    io::{self, Write},
};

const PROG_NAME: &str = env!("CARGO_PKG_NAME");
const AUTHORS: &str = env!("CARGO_PKG_AUTHORS");

#[derive()]
pub struct Engine {
    pub name: String,
    pub authors: Vec<String>,
    pub is_quit: bool,
    pub is_stopped: bool,
    pub is_ponderhit: bool,
    pub position: Box<Position>,
    pub options: HashMap<String, String>,
}

impl Engine {
    pub fn new(name: String, authors: Vec<String>) -> Self {
        Self {
            name,
            authors,
            is_quit: false,
            is_stopped: false,
            is_ponderhit: false,
            position: Box::new(Position::init()),
            options: HashMap::new(),
        }
    }

    pub fn handle_uci(&mut self, command: UciCommand) -> Result<Vec<String>> {
        let mut response: Vec<String> = vec![];
        match command {
            UciCommand::Quit => {
                self.is_quit = true;
            }
            UciCommand::Uci => {
                response.push(format!("id name {}", self.name));
                response.push(format!("id author {}", self.authors.join(", ")));
                response.push(String::from("uciok"))
            }
            UciCommand::UciNewGame => *self.position = Position::init(),
            UciCommand::IsReady => {
                response.push(String::from("readyok"));
            }
            UciCommand::SetOption(setoption) => {
                if let Some(val) = setoption.value {
                    self.options.insert(setoption.id, val);
                } else {
                    self.options.insert(setoption.id, String::from(""));
                };
            }
            UciCommand::Position(position) => {
                let mut new_position =
                    Position::from_fen(&position.initial).context("parsing fen")?;
                for m in position.moves {
                    new_position
                        .make_uci_move(&m)
                        .context("processing uci move")?;
                }
                *self.position = new_position;
            }
            UciCommand::Go(go) => {
                let mut si_builder = SearchInputBuilder::new((*self.position).clone());
                si_builder.max_depth = go.depth;
                let result = BasicSearch::search(si_builder.build());
                if let Some(search_output) = result {
                    response.push(format!("bestmove {}", search_output.best_move.to_uci()));
                } else {
                    response.push(format!("bestmove {}", NULLMOVE));
                }
            }
            UciCommand::Stop => {
                self.is_stopped = true;
            }
            UciCommand::PonderHit => {
                self.is_ponderhit = true;
            }
        };

        Ok(response)
    }
}

fn run() -> Result<()> {
    let mut engine = Engine::new(
        PROG_NAME.to_owned(),
        AUTHORS.split(":").map(|s| s.to_string()).collect(),
    );
    loop {
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Err(e) => {
                eprintln!("error reading input: {e}");
                io::stderr().flush()?;
                continue;
            }
            Ok(0) => break,
            _ => {}
        }
        let line = input.trim();
        let cmd = match UciCommand::parse(line) {
            Ok(Some(cmd)) => cmd,
            Ok(None) => {
                continue;
            }
            Err(e) => {
                eprintln!("cannot parse command: {e}");
                io::stderr().flush()?;
                continue;
            }
        };
        match engine.handle_uci(cmd) {
            Ok(res) => {
                for r in res {
                    println!("{r}");
                }
                io::stdout().flush()?;
            }
            Err(e) => {
                eprintln!("cannot run command: {e}");
                io::stderr().flush()?;
                continue;
            }
        }
        if engine.is_quit {
            break;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    if let Err(e) = run() {
        eprintln!("critical error {e}");
        Err(e)
    } else {
        Ok(())
    }
}
