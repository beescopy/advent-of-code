use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::result;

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

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
enum Operator {
    Plus,
    Times,
}

fn parse_from_str(input: &str) -> Option<Operator> {
    match input {
        "+" => Some(Operator::Plus),
        "*" => Some(Operator::Times),
        _ => None,
    }
}

fn calculator(numbers: Vec<u64>, operator: Operator) -> u64 {
    let mut result;
    match operator {
        Operator::Plus => {
            result = 0;
            for number in numbers {
                result += number;
            }
        }
        Operator::Times => {
            result = 1;
            for number in numbers {
                result *= number;
            }
        }
    }
    result
}

fn solution(input_file_name: &str, part: Part) -> io::Result<u64> {

    let input_file = File::open(input_file_name)?;

    let reader = BufReader::new(input_file);

    let mut grand_total: u64 = 0;
    let mut number_lines: Vec<Vec<u64>> = Vec::new();
    let mut operators: Vec<Operator> = Vec::new();

    for line in reader.lines() {
        let mut numbers: Vec<u64> = Vec::new();
        
        match line {
            Ok(line) => {
                let vars: Vec<&str> = line.split(' ').collect();
                dbg!(&vars);
                for var in vars {
                    if let Ok(number_value) = var.parse::<u64>() {
                        numbers.push(number_value);
                    } else if let Some(operator_value) = parse_from_str(var) {
                        operators.push(operator_value);
                    }
                }
                if numbers.len() > 0 {
                    number_lines.push(numbers);
                }
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    //dbg!(&number_lines);
    //dbg!(&operators);
    //dbg!(number_lines[0].len());
    //dbg!(number_lines.len());

    for i in 0..number_lines[0].len() {
        let mut list_of_values: Vec<u64> = Vec::new();
        for j in 0..number_lines.len() {
            //eprintln!("{i}{j}");
            //dbg!(number_lines[j][i]);
            list_of_values.push(number_lines[j][i]); 
        }
        dbg!(&list_of_values);
        dbg!(&operators[i]);
        let calculated_value = calculator(list_of_values, operators[i]);
        dbg!(calculated_value);
        grand_total += calculated_value;
    }


    Ok(grand_total)
}

fn main() -> io::Result<()> {
    
    let input = InputFile::Input.as_str();
    let input_test = InputFile::InputTest.as_str();

    let solution_1_test = solution(input_test, Part::One)?;
    let solution_1      = solution(input, Part::One)?;
    //let solution_2_test = solution(input_test, Part::Two)?;
    //let solution_2      = solution(input, Part::Two)?;

    assert_eq!(solution_1_test, 4277556);
    println!("{}", solution_1);
    return Ok(());
    /*
    assert_eq!(solution_1,      1);

    assert_eq!(solution_2_test, 1);
    println!("{}", solution_2);
    assert_eq!(solution_2, 1);
    */
}