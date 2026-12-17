# Chess Duelist
My chess engine.

"I'm gonna be the very best!" - this engine if it could talk.

## How to run?

```sh
cargo build --release
cargo test
```

The workspace has two binaries:

| Binary | Status | What it does |
| --- | --- | --- |
| `perft` | Working | Runs perft from any position and prints the node count |
| `engine` | In progress | Planned to be a UCI-compatible engine, playable with a UCI GUI |

### Generating lookup tables

Move tables are precomputed by a Python 3 script (standard lib only, no requirements!).
The generated `lookup_tables.rs` is checked in, so you shouldn't need to run it manually. But if you do:

```sh
cd <project root>
python scripts/gen_lookup_tables.py -m rust -f src/app/lookup_tables.rs
```

Use `-m json` to dump the tables as JSON for inspection, or leave out `-f` to print to stdout.

## Technical Tidbits
- Bitboards to represent pieces
- Precomputed attack tables, see script!
- Move generation verified against all Chess Programming Wiki perft positions to depth 5

### perft

```sh
# Starting position, depth 5
cargo run --release --bin perft -- --depth 5

# Any position from FEN
cargo run --release --bin perft -- --fen "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1" --depth 4

# Play moves first (UCI notation), then count from the resulting position
cargo run --release --bin perft -- --moves e2e4 e7e5 g1f3 --depth 4
```

| Option | Description |
| --- | --- |
| `-d, --depth <DEPTH>` | Depth to search (required) |
| `-f, --fen <FEN>` | Starting position in FEN (default: the standard starting position) |
| `-m, --moves <MOVES>...` | Moves in UCI notation (e.g. `e2e4`) to play before counting |
| `-h, --help` | Print help |

## LLM Statement
Engine is written by hand. Artisanal and organic!*

*Claude assisted in script writing, docs, bug finding, and doc + syntax search