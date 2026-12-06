#!/bin/env python3
# =================== #
# Advent of Code 2026 #
# day-02              #
# 2026-12-02          #
# 0wrx: AI:0          #
# =================== #

INPUT_PROGRAM: str = open("../../input/day-02/input.txt", "r").readline()
TEST_CASES = [["obbvb", 16, 1], ["roygbv", 11, 1], ["vbgyor", 30, 1], ["vvvvvv", 35, 1], ["rybryb", 32, 2], ["vrvbvg", 33, 2], ["groovyyoyo", 55, 2], ["roygbvroygbvroygbv", 103, 2]]
WAYPOINTS: [str] = list("roygbv")
LOGLEVEL: int = 2

# printing function for debug messages
def debug_print(msg: str, msg_level: int = 4) -> None:
    if msg_level <= LOGLEVEL:
        print(msg)

# compute the distance the robot will travel, using the program
def compute_travel(program: str, waypoints: [str]) -> int:
    robot_position: int = 0
    found_at_index: int = 0
    for instruction_to_search_for in program:
        waypoints = waypoints[found_at_index % 6:] + waypoints[: found_at_index % 6]
        debug_print(f"{instruction_to_search_for=}")
        debug_print(f"{waypoints=}")
        found_at_index= waypoints.index(instruction_to_search_for)
        if found_at_index == 0:
            found_at_index = 6
        robot_position += found_at_index
        debug_print(f"{robot_position=}")
    return robot_position

# count colors and assemble new program
def rearrange_program(program: str) -> str:
    new_program: str = ""
    for i in range(6):
        counter: int = 0
        color: str = "rvbgyo"[i]
        for character in program:
            if character == color:
                counter += 1
        new_program += color*counter
    return new_program

for test_case in TEST_CASES:
    program: str = test_case[0]
    if test_case[2] == 2:
        program: str = rearrange_program(program)
    expected_result: str = test_case[1]
    computed_result: int = compute_travel(program, WAYPOINTS)
    if computed_result == expected_result:
        debug_print("Test successful.", 2)
    else:
        debug_print(f"{computed_result=} is not {expected_result=}")

print(compute_travel(INPUT_PROGRAM, WAYPOINTS))
print(compute_travel(rearrange_program(INPUT_PROGRAM), WAYPOINTS))