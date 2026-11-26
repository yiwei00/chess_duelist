# script for generating lookup tables

import functools
import json
import argparse
import sys
import time

def to_rank_file(pos):
    return (pos // 8, pos % 8)

def to_pos(rank, file):
    return rank * 8 + file

def get_bitboard_pos(bitboard):
    return [
        pos for pos in range(64)
        if (bitboard & (1 << pos))
    ]

def blocker_code_to_bitboard(blocker_mask, code):
    active_bits = get_bitboard_pos(blocker_mask)
    masksize = len(active_bits)
    if code not in range(1 << masksize):
        raise ValueError(f"blocker code {code} out of range for mask {blocker_mask:#x}")
    bitboard = 0
    for pos_bit, bitboard_bit in enumerate(active_bits):
        bit = 1 if (code & (1 << pos_bit)) else 0
        bitboard |= bit << bitboard_bit
    return bitboard


def print_bitboard(bitboard, outfile = sys.stdout):
    for rank in range(8)[::-1]:
        rank_str = f"{rank+1} "
        for file in range(8):
            pos = to_pos(rank, file)
            if bitboard & (1 << pos):
                rank_str += "x"
            else:
                rank_str += "."
        outfile.write(rank_str + "\n")
    outfile.write("  ABCDEFGH" + "\n")

def bound_moves_and_reduce(possible_moves):
    possible_moves = list(set(possible_moves))
    move_pos = [
        to_pos(*m) for m in possible_moves
        if m[0] in range(8) and m[1] in range(8)
    ]
    return functools.reduce(
        lambda acc, next: acc | (1 << next), move_pos, 0
    )

def gen_boards_from_ideal_moves(ideal_moves):
    board = (to_rank_file(pos) for pos in range(64))
    unbounded_movelist = (
        ideal_moves(rank, file) for rank, file in board
    )
    return [
        bound_moves_and_reduce(ml)
        for ml in unbounded_movelist
    ]



def gen_knight_attacks():
    knight_ideals = lambda rank, file: [
        (rank + 1, file + 2),
        (rank + 2, file + 1),
        (rank + 1, file - 2),
        (rank + 2, file - 1),
        (rank - 1, file + 2),
        (rank - 2, file + 1),
        (rank - 1, file - 2),
        (rank - 2, file - 1),
    ]
    return gen_boards_from_ideal_moves(knight_ideals)

def gen_wpawn_attacks():
    wpawn_ideals = lambda rank, file: [
        (rank + 1, file - 1),
        (rank + 1, file + 1),
    ]
    return gen_boards_from_ideal_moves(wpawn_ideals)

def gen_bpawn_attacks():
    bpawn_ideals = lambda rank, file: [
        (rank - 1, file - 1),
        (rank - 1, file + 1),
    ]
    return gen_boards_from_ideal_moves(bpawn_ideals)

def gen_king_attacks():
    king_ideals = lambda rank, file: [
        (rank + 0, file + 1),
        (rank + 1, file + 1),
        (rank + 1, file + 0),
        (rank + 1, file - 1),
        (rank + 0, file - 1),
        (rank - 1, file - 1),
        (rank - 1, file + 0),
        (rank - 1, file + 1),
    ]
    return gen_boards_from_ideal_moves(king_ideals)

def gen_rook_rays():
    rook_ideals = lambda rank, file: [
        (rank, f) for f in range(8) if f != file
    ] + [
        (r, file) for r in range(8) if r != rank
    ]
    return gen_boards_from_ideal_moves(rook_ideals)

def gen_bishop_rays():
    bishop_ideals = lambda rank, file: [
        (rank + off, file + off) for off in range(-7, 8) if off != 0
    ] + [
        (rank + off, file - off) for off in range(-7, 8) if off != 0
    ]
    return gen_boards_from_ideal_moves(bishop_ideals)

def gen_rook_blocker_masks():
    blocker_ideals = lambda rank, file: [
        (rank, f) for f in range(8)
        if f != file and f in range(1, 7)
    ] + [
        (r, file) for r in range(8)
        if r != rank and r in range(1, 7)
    ]
    return gen_boards_from_ideal_moves(blocker_ideals)

def gen_bishop_blocker_masks():
    border_mask = 0
    for pos in range(64):
        rank, file = to_rank_file(pos)
        if rank not in range(1, 7) or file not in range(1, 7):
            border_mask |= (1 << pos)
    bishop_moves = gen_bishop_rays()
    return [
        moves & ~border_mask for moves in bishop_moves
    ]

ROOK_DIRECTIONS = ((1, 0), (-1, 0), (0, 1), (0, -1))
BISHOP_DIRECTIONS = ((1, 1), (1, -1), (-1, 1), (-1, -1))

def slide_attacks(rank, file, blocker_board, directions):
    move_board = 0
    for dr, df in directions:
        r, f = rank + dr, file + df
        while r in range(8) and f in range(8):
            move_board |= 1 << to_pos(r, f)
            if blocker_board & (1 << to_pos(r, f)):
                break
            r, f = r + dr, f + df
    return move_board

def gen_slider_attack_table(blocker_masks, directions):
    return [
        [
            slide_attacks(
                *to_rank_file(pos),
                blocker_code_to_bitboard(mask, code),
                directions
            )
            for code in range(1 << mask.bit_count())
        ]
        for pos, mask in enumerate(blocker_masks)
    ]

def gen_rook_attacks(blocker_masks):
    return gen_slider_attack_table(blocker_masks, ROOK_DIRECTIONS)

def gen_bishop_attacks(blocker_masks):
    return gen_slider_attack_table(blocker_masks, BISHOP_DIRECTIONS)

def write_file_rust_mode(data, outfile):
    script_name = __file__.replace("\\", "/").split("/")[-1]
    rust_preamble = (
        f"// @generated by scripts/{script_name}. Do not edit by hand.\n"
        "#![allow(dead_code)]\n"
        "use crate::board::BitBoard;\n\n"
    )

    def bitboard_array_literal(values):
        # mask to 64 bits in case Python produced negatives via ~ or shifts
        return "[" + ", ".join(f"BitBoard::new(0x{v & 0xFFFF_FFFF_FFFF_FFFF:016x})" for v in values) + "]"

    outfile.write(rust_preamble)
    for name, table in data.items():
        static_name = name.upper()
        is_nested = bool(table) and isinstance(table[0], list)
        if is_nested:
            for square, inner in enumerate(table):
                outfile.write(f"static {static_name}_{square}: [BitBoard; {len(inner)}] = "
                              f"{bitboard_array_literal(inner)};\n")
            square_refs = ", ".join(f"&{static_name}_{square}" for square in range(len(table)))
            outfile.write(f"\npub static {static_name}: [&[BitBoard]; {len(table)}] = [{square_refs}];\n\n")
        else:
            outfile.write(f"pub static {static_name}: [BitBoard; {len(table)}] = "
                          f"{bitboard_array_literal(table)};\n\n")


def main():
    argparser = argparse.ArgumentParser(
        prog="ChessDuelist.MoveGen",
        description=(
            "Precompute move tables for Chess Duelist\n"
            "Computed values will output to stdout unless a file is specified."
        ),
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    argparser.add_argument("-f", "--file", help="output file for script")
    argparser.add_argument(
        "-q", "--quiet",
        action="store_true",
        help="does not output to stdout if file not specified"
    )
    argparser.add_argument(
        "-m", "--mode",
        choices=["json", "rust", "auto"],
        help="Output data as either json or rust code (for export)",
        default="auto"
    )
    args = argparser.parse_args()
    print("generating basic moveset...", end=" ", file=sys.stderr)
    start_time = time.process_time()
    output = {
        "knight_attacks": gen_knight_attacks(),
        "wpawn_attacks": gen_wpawn_attacks(),
        "bpawn_attacks": gen_bpawn_attacks(),
        "king_attacks": gen_king_attacks(),
        "rook_rays": gen_rook_rays(),
        "bishop_rays": gen_bishop_rays()
    }
    print(f"Finished in {time.process_time() - start_time}s", file=sys.stderr)
    print("generating rook blocker table...", end=" ", file=sys.stderr)
    start_time = time.process_time()
    rook_blocker_masks = gen_rook_blocker_masks()
    rook_attacks = gen_rook_attacks(rook_blocker_masks)
    output["rook_blocker_masks"] = rook_blocker_masks
    output["rook_attacks"] = rook_attacks
    print(f"Finished in {time.process_time() - start_time}s", file=sys.stderr)
    print("generating bishop blocker table...", end=" ", file=sys.stderr)
    start_time = time.process_time()
    bishop_blocker_masks = gen_bishop_blocker_masks()
    bishop_attacks = gen_bishop_attacks(bishop_blocker_masks)
    output["bishop_blocker_masks"] = bishop_blocker_masks
    output["bishop_attacks"] = bishop_attacks
    print(f"Finished in {time.process_time() - start_time}s", file=sys.stderr)

    # # visualize mask and blocker
    import random

    print("Sample rook blocker + attack: ", file=sys.stderr)
    pos_to_see = random.choice(list(range(64)))
    print(f"pos picked: {to_rank_file(pos_to_see)}", file=sys.stderr)
    attacks = rook_attacks[pos_to_see]
    rand_code = random.choice(list(range(len(attacks))))
    print("Rays: ", file=sys.stderr)
    print_bitboard(output["rook_rays"][pos_to_see])
    print("Blockers: ", file=sys.stderr)
    print_bitboard(blocker_code_to_bitboard(
        rook_blocker_masks[pos_to_see], rand_code
    ), outfile=sys.stderr)
    print("Attack: ", file=sys.stderr)
    print_bitboard(attacks[rand_code], outfile=sys.stderr)

    print("Sample bishop blocker + attack: ", file=sys.stderr)
    pos_to_see = random.choice(list(range(64)))
    print(f"pos picked: {to_rank_file(pos_to_see)}", file=sys.stderr)
    attacks = bishop_attacks[pos_to_see]
    rand_code = random.choice(list(range(len(attacks))))
    print("Rays: ", file=sys.stderr)
    print_bitboard(output["bishop_rays"][pos_to_see])
    print("Blockers: ", file=sys.stderr)
    print_bitboard(blocker_code_to_bitboard(
        bishop_blocker_masks[pos_to_see], rand_code
    ), outfile=sys.stderr)
    print("Attack: ", file=sys.stderr)
    print_bitboard(attacks[rand_code], outfile=sys.stderr)

    mode = args.mode
    if mode == "auto":
        mode = "rust" if args.file and args.file.endswith(".rs") else "json"

    if (not args.file) and args.quiet:
        return 0
    def write_output(f):
        if mode == "json":
            json.dump(output, f, indent=2)
        else:
            write_file_rust_mode(output, f)

    if args.file:
        with open(args.file, "w", encoding="utf-8") as f:
            write_output(f)
    else:
        write_output(sys.stdout)
    return 0

if __name__ == "__main__":
    sys.exit(main())