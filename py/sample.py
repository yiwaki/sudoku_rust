import sys
import time

import numpy as np
from jaxtyping import UInt16
from numpy.typing import NDArray

from sudoku_rust import __version__, check, solve

print(f"sudoku-rust ver.{__version__}")


def print_sudoku(board: UInt16[NDArray, "9 9"]) -> None:  # noqa: F722
    HORIZONTAL_LINE = "+-----+-----+-----+"

    for row in range(9):
        # 3行ごとに横線を表示
        if row % 3 == 0:
            print(HORIZONTAL_LINE)

        row_str = ""
        for col in range(9):
            # 3列ごとに縦線を表示
            if col % 3 == 0:
                row_str += "|"
            else:
                row_str += " "

            # ブロック内の位置に応じてスペースを調整
            if col == 0:
                row_str += f"{board[row, col]}"
            elif col % 3 == 2:
                row_str += f"{board[row, col]}"
            else:
                row_str += f"{board[row, col]}"

        row_str += "|"
        print(row_str)

    # 最後の横線を表示
    print(HORIZONTAL_LINE)


if len(sys.argv) == 1:
    print(f"usage: {sys.argv[0]} filename")
    exit(1)

try:
    filepath = sys.argv[1]
    x = np.loadtxt(filepath, delimiter=",").astype(np.uint16)
    print("Problem:")
    print_sudoku(x)

    start = time.perf_counter()

    y = solve(x)

    end = time.perf_counter()
    elapsed = end - start

    print("Solution:")
    print_sudoku(y)

    print(f"elapsed time: {elapsed:.6f}")

except Exception as e:
    print(f"Error: {e}", file=sys.stderr)
    exit(1)

assert np.all((x == y) == (x != 0)), (
    "The solution is not consistent with the input problem."
)
assert check(y), "The solution is invalid."
