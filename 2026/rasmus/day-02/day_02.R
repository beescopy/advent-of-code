# ============== #
# Advent of Code #
# Day 02         #
# 02/12/2026     #
# Orwx: AI: 0    #
# ============== #

rm(list = ls())

# Set working directory to location of current file
setwd(dirname(rstudioapi::getActiveDocumentContext()$path))

# Load required packages
library(stringr)

# Load program
program <- scan("input.txt", what="")

# Define function to calculate travelled distance
get_distance <- function (program) {
  
  # Segment program into individual waypoints
  waypoints <- strsplit(program,
                        split = "") |>
    unlist()
  
  # Define repeating color pattern
  pattern <- "roygbv"
  
  # Initial position
  position <- "r"
  
  # Create empty list for individual distances
  distances <- list()
  
  # Continue travelling until robot arrives at last waypoint
  for (i in 1:length(waypoints)) {
    
    # Get next instruction
    instruction <- waypoints[i]
    
    # If current position is instructed waypoint, travel maximum distance
    if (position == instruction) {
      next_distance <- nchar(pattern)
      
      # Add travelled distance to list
      distances[[i]] <- next_distance
      next
    } else { # Otherwise calculate distance
      
      # Initialize next distance
      next_distance <- 0
      
      # Get next five waypoints from current position
      next_waypoints <- c(
        str_replace_na(strsplit(pattern, position)[[1]][2], ""),
        str_replace_na(strsplit(pattern, position)[[1]][1], "")
      ) |> 
        paste(collapse = "") |>
        strsplit(split = "") |>
        unlist()
      
      # Loop through next waypoints
      for (next_waypoint in next_waypoints) {
        
        # Increase travel distance at each waypoint
        next_distance <- next_distance + 1
        
        # Check if next waypoint matches instruction
        if (next_waypoint == instruction) {
          
          # Add travelled distance to list
          distances[[i]] <- next_distance
          next
        }
      }
    }
    
    # Update current position
    position <- instruction
  }
  
  # Finally, sum all travelled distances to get total
  distances |> 
    unlist() |> 
    sum()
}

# Apply function to original program
get_distance(program)

# Define function to maximize travelled distance
max_distance <- function (program) {
  
  # Segment program into individual waypoints
  waypoints <- strsplit(program,
                        split = "") |>
    unlist()
  
  # Define repeating color pattern
  pattern <- "roygbv"
  
  # Split color pattern
  split_pattern <- strsplit(pattern,
                            split = "") |>
    unlist()
  
  # Remove initial position and reverse colors
  rev_split_pattern <- split_pattern[-1] |>
    rev()
  
  # Add initial position again
  rev_split_pattern <- c("r", rev_split_pattern)
  
  # Order the waypoints accordingly
  waypoints <- waypoints[order(match(waypoints, rev_split_pattern))]
  
  # Initial position
  position <- "r"
  
  # Create empty list for individual distances
  distances <- list()
  
  # Continue travelling until robot arrives at last waypoint
  for (i in 1:length(waypoints)) {
    
    # Get next instruction
    instruction <- waypoints[i]
    
    # If current position is instructed waypoint, travel maximum distance
    if (position == instruction) {
      next_distance <- nchar(pattern)
      
      # Add travelled distance to list
      distances[[i]] <- next_distance
      next
    } else { # Otherwise calculate distance
      
      # Initialize next distance
      next_distance <- 0
      
      # Get next five waypoints from current position
      next_waypoints <- c(
        str_replace_na(strsplit(pattern, position)[[1]][2], ""),
        str_replace_na(strsplit(pattern, position)[[1]][1], "")
      ) |> 
        paste(collapse = "") |>
        strsplit(split = "") |>
        unlist()
      
      # Loop through next waypoints
      for (next_waypoint in next_waypoints) {
        
        # Increase travel distance at each waypoint
        next_distance <- next_distance + 1
        
        # Check if next waypoint matches instruction
        if (next_waypoint == instruction) {
          
          # Add travelled distance to list
          distances[[i]] <- next_distance
          next
        }
      }
    }
    
    # Update current position
    position <- instruction
  }
  
  # Finally, sum all travelled distances to get total
  distances |> 
    unlist() |> 
    sum()
}

# Apply maximize distance function
max_distance(program)
