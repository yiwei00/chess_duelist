import sys


def to_rank_file(pos):
    return (pos // 8, pos % 8)

def to_pos(rank, file):
    return rank * 8 + file
# prints bitboard for debugging purposes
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


