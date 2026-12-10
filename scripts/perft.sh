#!/bin/bash
PERFT_BIN="${PWD}/../target/release/chess_duelist.exe"

depth="$1"
fen="$2"
moves="$3"

if [ -n "$moves" ]; then
    exec "$PERFT_BIN" -f "$fen" -d "$depth" -m $moves
else
    exec "$PERFT_BIN" -f "$fen" -d "$depth"
fi