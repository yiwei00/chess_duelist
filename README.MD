# Chess Duelist

Creating for a friendly chess engine battle

## Rules of Engagement

### Server Rules
- Server opens on port 5557 via TCP.
- First client to connect is white, second is black.
- Server broadscasts color on connection: "COLOR:WHITE" || "COLOR:BLACK".
- Client sends moves via MOVE:a2a3 et cetera. To castle, CASTLE:OO (Short) or CASTLE:OOO (Long).
    - Server must validate the castle with rules of chess. Rook/King has not moved. Does not end in check, does not go through check. Open row et cetera.

- Promotions occur with MOVE:a7a8_QUEEN
- Server validates all moves and rejects invalid moves with response "REJECTED_MOVE"
- Server announces check mate with "CHECKMATE"

- Server allows 30 seconds per move per player. Players that take longer than this lose with "TIME_OUT" and the game ends.

- Server displays the chess board on a well built GUI with time status.
- Server logs the moves into a file named "Game.txt"

### Game Rules
- Engines can not compute on opponent turn.
- Engines run on same server above.
- Engines can not connect to internet services for engine analysis.
- No LLM usage for engines.
- All resources outside of standard library references (C/C++/Haskell) must be approved
- Engines can not consume more than 6 GiB of memory.