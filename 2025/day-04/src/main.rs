use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn print_shelf(shelf: &Vec<Vec<char>>) {
    for row in shelf {
        let mut row_str: String = String::new();
        for cell in row {
            row_str.push(*cell);
        }
        //eprintln!("{}", row_str);
    }
}

fn count_neighbors(shelf: &Vec<Vec<char>>, cell_row: i32, cell_col: i32) -> i32 {
    let mut count = 0;
    for row_id in cell_row-1 ..= cell_row+1 {
        if row_id < 0 || row_id >= shelf.len() as i32 { continue; }
        for col_id in cell_col-1 ..= cell_col+1 {
            if col_id < 0 || col_id >= shelf[row_id as usize].len() as i32 || col_id == cell_col && row_id == cell_row { continue; }
            if shelf[row_id as usize][col_id as usize] == '@' {count += 1;}
        }
    }
    //eprintln!("{}-{}: {} has {} neighbors", cell_row, cell_col, shelf[cell_row as usize][cell_col as usize], count);
    count
}

fn main() -> io::Result<()> {
    const FILE_NAME: &str = "./input.txt";

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);

    const PART_TWO: bool = true;

    let mut shelf: Vec<Vec<char>> = vec![];

    for line in reader.lines() {
        match line {
            Ok(line) => {
                let mut row: Vec<char> = Vec::new();
                for cell in line.chars() {
                    row.push(cell);
                }
                //eprintln!("{}", line);
                shelf.push(row);
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    let mut total_count = 0;

    loop {
        let mut done_anything = false;
        for row_id in 0..shelf.len() {
            for col_id in 0..shelf[row_id].len() {
                if shelf[row_id][col_id] == '.' { continue; }
                if count_neighbors(&shelf, row_id as i32, col_id as i32) < 4 {
                    //eprintln!("cell {} {} is accessible", row_id, col_id);
                    total_count += 1;
                    if PART_TWO {
                        done_anything = true;
                        shelf[row_id][col_id] = '.';
                        print_shelf(&shelf);
                    }
                }
            }
        }
        
        if !done_anything { break; }
    }

    println!("{:?}", total_count);

    Ok(())
}
