#!/bin/env python3
#0wrx:AI:0

input_test = open("../../input/day-02/input-test.txt", "r").readline()
input_real = open("../../input/day-02/input.txt", "r").readline()
test_cases = [["obbvb", 16, 1], ["roygbv", 11, 1], ["vbgyor", 30, 1], ["vvvvvv", 35, 1], ["rybryb", 32, 2]]

waypoints = "roygbv"
print(waypoints)
print(waypoints[1:]+waypoints[:1])

for i in range(20):
    i = i % len(waypoints)
    print(waypoints[i:]+waypoints[:i])

#my_str = input()

LEVEL = 4

def debug_print(msg : str, msg_level : int = 4) -> None:
    if msg_level <= LEVEL:
        print(msg)

def compute_travel(program : str, waypoints : [str]) -> int:
    debug_print(program)
    debug_print(waypoints)
    robot_position = 0
    found_at_index = 0
    for instruction in program:
        waypoints = waypoints[found_at_index % 6:] + waypoints[: found_at_index % 6]
        debug_print("searching for: " + str(instruction))
        debug_print("searching in: ")
        debug_print(waypoints)
        found_at_index = waypoints.index(instruction)
        debug_print("found at index: " + str(found_at_index))
        if found_at_index == 0:
            found_at_index = 6
        debug_print("found at index: " + str(found_at_index))
        robot_position += found_at_index
        debug_print("robot is now at: " + str(robot_position))
    return robot_position

def rearrange_program(program : str) -> str:
    new_program = ""
    for i in range(6):
        counter = 0
        color = "rvbgyo"[i]
        print(color)
        for character in program:
            if character == color:
                counter += 1

        new_program += color*counter
    return new_program

for test_case in test_cases:
    debug_print(test_case)
    program = test_case[0]
    debug_print("program: " + program)
    if test_case[2] == 2:
        program = rearrange_program(program)
        debug_print("program (rearranged): " + program)
    expected_result = test_case[1]
    computed_result = compute_travel(program, list(waypoints))
    if computed_result == expected_result:
        debug_print("Test successful.", 2)
    else:
        debug_print("computed_result: " + str(computed_result) + " does not match expected_result " + str(expected_result), 2)

print(compute_travel(input_real, list(waypoints)))
print(compute_travel(rearrange_program(input_real), list(waypoints)))

print(input_real)
print(rearrange_program(input_real))