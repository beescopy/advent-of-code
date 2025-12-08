use std::fs::File;
use std::io::{self, BufRead, BufReader};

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


    for line in reader.lines() {
        match line {
            Ok(line) => {
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    Ok(1)

}

fn main() -> io::Result<()> {
    
    let input = InputFile::Input.as_str();
    let input_test = InputFile::InputTest.as_str();

    let solution_1_test = solution(input_test, Part::One)?;
    assert_eq!(solution_1_test, 1);

    let solution_1      = solution(input, Part::One)?;
    println!("{}", solution_1);
    assert_eq!(solution_1,      1);
    
    let solution_2_test = solution(input_test, Part::Two)?;
    assert_eq!(solution_2_test, 1);
    
    let solution_2      = solution(input, Part::Two)?;
    println!("{}", solution_2);
    assert_eq!(solution_2, 1);

    return Ok(());
}