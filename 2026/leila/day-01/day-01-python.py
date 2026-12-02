from collections import Counter

# Load in data
with open('../../input/day-01/input.txt', 'r') as file:
    input = [int(line.strip()) for line in file]

# Count instances of each list element
c = Counter(input)

# Identify three most common IDs
most_common = c.most_common(3)
print(f"The most common IDs and their respective frequencies are:", most_common)

# Create empty list
frequent_IDs = []

# Fill list with most common IDs
for key,val in most_common:
        frequent_IDs.append(key)

# Multiply most common IDs
result_1 = frequent_IDs[0] * frequent_IDs[1] * frequent_IDs[2]
print(f"The three most common IDs multiplied:", result_1)


# Identify three least common IDs
least_common = c.most_common()[:-3-1:-1] 
print(f"The least common IDs and their respective frequencies are:", least_common)

# Create empty list
infrequent_IDs = []

# Fill list with least common IDs
for key,val in least_common:
        infrequent_IDs.append(key)

# Multiply least common IDs
result_2 = infrequent_IDs[0] * infrequent_IDs[1] * infrequent_IDs[2]
print(f"The three least common IDs multiplied:", result_2)