# ============== #
# Advent of Code #
# Day 01         #
# 01/12/2026     #
# 0wrx: AI:0     #
# ============== #

rm(list = ls())

# Set working directory to location of current file
setwd(dirname(rstudioapi::getActiveDocumentContext()$path))

# Load input file
input <- read.table("input.txt",
                    col.names = "ID")

# Identify three most common IDs and multiply them
input |>
  table() |>
  sort(decreasing = TRUE) |> 
  head(3) |>
  names() |>
  as.integer() |>
  prod()

# Identify three least common IDs and multiply them
input |>
  table() |>
  sort(decreasing = TRUE) |>
  tail(3) |>
  names() |>
  as.integer() |>
  prod()
