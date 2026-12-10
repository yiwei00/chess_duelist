import sys
import argparse
from util import print_bitboard

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("boards", nargs="*", type=int)
    args = parser.parse_args()

    for b in args.boards:
        print_bitboard(b)

if __name__ == "__main__":
    sys.exit(main())
