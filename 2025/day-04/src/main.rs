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

#[derive(PartialEq, Eq, Debug)]
enum InputFile {
    Input,
    InputTest,
}

impl InputFile {
    fn as_str(&self) -> &'static str {
        match self {
            InputFile::Input => "./input.txt",
            InputFile::InputTest => "./input-test.txt",
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
enum Part {
    One,
    Two,
}

fn solution(input_file_name: &str, part: Part) -> io::Result<i32> {

    let input_file = File::open(input_file_name)?;

    let reader = BufReader::new(input_file);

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
                    if part == Part::Two {
                        done_anything = true;
                        shelf[row_id][col_id] = '.';
                        print_shelf(&shelf);
                    }
                }
            }
        }
        
        if !done_anything { break; }
    }

    Ok(total_count)

}



fn main() -> io::Result<()> {
    
    let input = InputFile::Input.as_str();
    let input_test = InputFile::InputTest.as_str();

    let solution_1_test = solution(input_test, Part::One)?;
    let solution_1 = solution(input, Part::One)?;
    let solution_2_test = solution(input_test, Part::Two)?;
    let solution_2 =solution(input, Part::Two)?;

    assert_eq!(solution_1_test, 13);
    println!("{}", solution_1);
    assert_eq!(solution_1, 1489);

    assert_eq!(solution_2_test, 43);
    println!("{}", solution_2);
    assert_eq!(solution_2, 8890);

    Ok(())
}
