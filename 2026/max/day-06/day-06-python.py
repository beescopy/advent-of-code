#!/bin/env python3
# =================== #
# Advent of Code 2026 #
# day-06              #
# 2026-12-06          #
# 0wrx: AI:0          #
# =================== #

INPUT_TEST = open("../../input/day-06/input-test.txt", "r")
INPUT = open("../../input/day-06/input.txt", "r")
EXPECTED_RESULT_TEST = 6
EXPECTED_RESULT = 0
INPUT_ARR: [str] = []

connection_counter: [int] = [0]*10000
candidates: [int] = []

def comprehend_input_line(line: str) -> []:
    line: str = line[:-1]
    list_temp: [str] = line.split("-")
    light_id: int = int(list_temp[0])
    connections: [int] = [int(x) for x in list_temp[1].split(",")]
    return [light_id, connections]

for line in INPUT:
    INPUT_ARR.append(line)
    light_id, connections = comprehend_input_line(line)
    for connection in  connections:
        connection_counter[light_id] += 1
        connection_counter[connection] += 1

for light, connection_counter in enumerate(connection_counter):
    if connection_counter == 4:
        candidates.append(light)

#if len(candidates) == 1:
print(candidates)
while len(candidates) != 1:
    for line in INPUT_ARR:
        light_id, connections = comprehend_input_line(line)

print(candidates[0])
