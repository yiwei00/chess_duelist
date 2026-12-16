use rand::prelude::*;
use rand::rngs::Xoshiro256PlusPlus;
use std::sync::OnceLock;
use std::time;

static TURN_OFFSET: usize = 64 * 12;
static WKCASTLE_OFFSET: usize = TURN_OFFSET + 1;
static WQCASTLE_OFFSET: usize = TURN_OFFSET + 2;
static BKCASTLE_OFFSET: usize = TURN_OFFSET + 3;
static BQCASTLE_OFFSET: usize = TURN_OFFSET + 4;
static EP_OFFSET_START: usize = TURN_OFFSET + 5;
static ZOBRISTKEY_SIZE: usize = 64 * 12 + 1 + 4 + 8;

struct ZobristKey {
    pub data: Box<[u64; ZOBRISTKEY_SIZE]>,
    _make_private: (),
}

static ZKEY_INSTANCE: OnceLock<ZobristKey> = OnceLock::new();

fn zobrist() -> &'static ZobristKey {
    if ZKEY_INSTANCE.get().is_none() {
        init_zobrist(
            time::SystemTime::now()
                .duration_since(time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        );
    }
    ZKEY_INSTANCE.get().unwrap()
}

pub fn init_zobrist(seed: u64) {
    let mut rng = Xoshiro256PlusPlus::seed_from_u64(seed);
    let mut data = Box::new([0u64; ZOBRISTKEY_SIZE]);
    for n in data.iter_mut() {
        *n = rng.next_u64();
    }
    ZKEY_INSTANCE
        .set(ZobristKey {
            data,
            _make_private: (),
        })
        .unwrap_or_else(|_| unreachable!());
}

pub fn zobrist_piece_square(piece: usize, sq: usize) -> u64 {
    zobrist().data[piece * 64 + sq]
}

pub fn zobrist_black_to_move() -> u64 {
    zobrist().data[TURN_OFFSET]
}

pub fn zobrist_wkcastle() -> u64 {
    zobrist().data[WKCASTLE_OFFSET]
}

pub fn zobrist_wqcastle() -> u64 {
    zobrist().data[WQCASTLE_OFFSET]
}

pub fn zobrist_bkcastle() -> u64 {
    zobrist().data[BKCASTLE_OFFSET]
}

pub fn zobrist_bqcastle() -> u64 {
    zobrist().data[BQCASTLE_OFFSET]
}

pub fn zobrist_ep_file(file: u8) -> u64 {
    let file_offset: usize = file as usize % 8;
    zobrist().data[EP_OFFSET_START + file_offset]
}
