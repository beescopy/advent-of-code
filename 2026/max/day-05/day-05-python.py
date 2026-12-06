#!/bin/env python3
# =================== #
# Advent of Code 2026 #
# day-05              #
# 2026-12-05          #
# 0wrx: AI:0          #
# =================== #

INPUT_TEST: str = open("../../input/day-05/input-test.txt", "r").readline()
INPUT: str = open("../../input/day-05/input.txt", "r").readline()
EXPECTED_RESULT_TEST: int = 4268
EXPECTED_RESULT_TEST_PART_2: int = 35332647
EXPECTED_RESULT: int = 27409
EXPECTED_RESULT_PART_2: int# = ?

def button_press(input_value: int, button: str) -> int:
    modes: [str] = ["*", "/", "->", "oct", "bksp"]
    sep: str = ""
    for mode in modes:
        if mode in button:
            sep = mode
            break
    
    if sep == "":
        button_number = int(button)
    else:
        button_number: [int] = [int(x) for x in button.split(sep) if len(x)>0]

    match sep:
        case "*":
            return_value: int = input_value * button_number[0]
        case "/":
            return_value: int = input_value // button_number[0]
        case "->":
            return_value: int = int(str(input_value).replace(str(button_number[0]), str(button_number[1])))
        case "oct":
            return_value: int = int(str(oct(input_value))[2:])
        case "bksp":
            if len(str(input_value)) == 1:
                return_value: int = 0
            else:
                return_value: int = int(str(input_value)[:-1])
        case _:
            if input_value == 0:
                return_value: int = int(button_number)
            else:
                return_value: int = int(str(input_value) + str(button_number))
                
    if len(str(return_value))>4:
        return input_value
    return return_value

for run in [INPUT_TEST, INPUT]:
    buttons: [str] = [x[1:-1] for x in run.split(" ")]

    reachable_numbers: [int] = []

    for button_a in buttons:
        for button_b in buttons:
            for button_c in buttons:
                value: int = 0
                value = button_press(button_press(button_press(value, button_a), button_b), button_c)
                reachable_numbers.append(value)
                print(f"{reachable_numbers=}")

    reachable_numbers = set(reachable_numbers)
    print(f"{reachable_numbers=}")
    result = sum(reachable_numbers)
    print(f"{result=}")

print(f"should be 3")
print(button_press(0,"3"))

print(f"should be 33")
print(button_press(button_press(0,"3"),"3"))

print(f"should be 0")
print(button_press(0,"*11"))

print(f"should be 1353")
print(button_press(123,"*11"))

print(f"should be 16")
print(button_press(118,"/7"))

print(f"should be 2")
print(button_press(16,"/7"))

print(f"should be 808")
print(button_press(101,"1->8"))

print(f"should be 8")
print(button_press(0,"0->8"))

print(f"should be 173")
print(button_press(123,"oct"))

print(f"should be 255")
print(button_press(173,"oct"))

print(f"should be 2")
print(button_press(26,"bksp"))

print(f"should be 0")
print(button_press(2,"bksp"))

print(f"should be 0")
print(button_press(0,"bksp"))
