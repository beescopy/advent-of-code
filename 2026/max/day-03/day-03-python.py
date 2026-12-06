#!/bin/env python3
# =================== #
# Advent of Code 2026 #
# day-03              #
# 2026-12-03          #
# 0wrx: AI:0          #
# =================== #

FILE_CONTENT = open("../../input/day-03/input.txt", "r")
LOGLEVEL: int = 4

# printing function for debug messages
def debug_print(msg : str, msg_level : int = 4) -> None:
    if msg_level <= LOGLEVEL:
        print(msg)

def var_debug(msg : str, msg_level : int = 4) -> None:
    if msg_level <= LOGLEVEL:
        print(f"{msg=}")

forest: [str] = []
square_counter: int = 0

for line in FILE_CONTENT:
    forest.append(line[:-1])

height: int = len(forest)
width: int = len(forest[0])

print(f"{height=}")
print(f"{width=}")

#forest = ["#...#",".....",".....",".....","#...#"]
#forest = ["#.###",".##.#","##.##",".#.#.",".##.#"]
#forest = ["#####","#####","#####","#####","#####"]
#height = 5
#width = 5

for y,line in enumerate(forest):
    print(f"{y=}")
    print(f"{line=}")
    for x,cell in enumerate(line):
        print(f"{x=}")
        print(f"{cell=}")
        if cell == "#":
            for a in range(1, min(width - x, height - y)):
                print(f"{a=}")
                print(f"{cell=}")
                print(f"{y + a=}")
                print(f"{x + a=}")
                print(f"{forest[y + a][x]=}")
                print(f"{forest[y][x + a]=}")
                print(f"{forest[y + a][x + a]=}")
                if "###" == forest[y + a][x] + forest[y][x + a] + forest[y + a][x + a]:
                    square_counter += 1

print(square_counter)
