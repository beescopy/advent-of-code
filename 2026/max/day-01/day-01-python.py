#!/bin/env python3
# =================== #
# Advent of Code 2026 #
# day-01              #
# 2026-12-01          #
# 0wrx: AI:0          #
# =================== #

import sys

def get_product_of_three_biggest(list : [int], lowest_possible : int = 0) -> int:
    result = 1
    for i in range(3):
        seen_minimum = max(list_of_nums)
        least_common = list_of_nums.index(seen_minimum)
        list_of_nums[least_common] = lowest_possible
        result *= least_common
    return result

content = open("../../input/day-01/input.txt", "r")
list_of_nums = [0]*1000

# count occurrences
for line in content:
    list_of_nums[int(line)] += 1

print(get_product_of_three_biggest(list_of_nums))

# reverse list
result = 1
for index,value in enumerate(list_of_nums):
    if value == 0:
        list_of_nums[index] = sys.maxsize
    list_of_nums[index] *= -1
    
print(get_product_of_three_biggest(list_of_nums, -sys.maxsize))
