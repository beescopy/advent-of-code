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

fn normalize_ranges(ranges: Vec<(u64, u64)>) -> Vec<(u64, u64)>{
    let mut ranges_a = ranges.clone();
    let mut ranges_b = ranges.clone();
    let mut return_ranges = ranges.clone();
    loop {
        eprintln!("----------------------------------------------------------------------");
        dbg!(&ranges_a);
        dbg!(&ranges_b);
        dbg!(&return_ranges);
        let mut did_something = false;
        'outer: for (a, range_a) in ranges_a.iter().enumerate() {
            for (b, range_b) in ranges_b.iter().enumerate() {
                if a == b { continue; }
                if range_a.0 > range_b.0 && range_a.1 < range_b.1 {
                    eprintln!("case 1");
                    return_ranges[a].0 = range_b.0;
                    return_ranges[a].1 = range_b.1;
                    return_ranges.remove(b);
                    did_something = true;
                    break 'outer;
                } else if  range_a.0 <= range_b.0 && range_a.1 >= range_b.0 && range_a.1 <= range_b.1 {
                    eprintln!("case 2");
                    dbg!(range_a);
                    dbg!(range_b);
                    return_ranges[a].0 = range_a.0;
                    return_ranges[a].1 = range_b.1;
                    return_ranges.remove(b);
                    did_something = true;
                    break 'outer;
                }
            }
        }
        if !did_something { break; }
        ranges_a = return_ranges.clone();
        ranges_b = return_ranges.clone();
    }
    return_ranges
}

fn solution(input_file_name: &str, part: Part) -> io::Result<u64> {

    let input_file = File::open(input_file_name)?;

    let reader = BufReader::new(input_file);

    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut fresh_counter: u64 = 0;
    let mut fresh_counter_2: u64 = 0;

    for line in reader.lines() {

        match line {
            Ok(line) => {
                if let Some(index) = line.find('-') {
                    let (range_start, range_end) = line.split_at(index);
                    let range_start_num: u64 = range_start.parse().expect("u64 convertible string");
                    let range_end_num: u64 = range_end[1..].parse().expect("u64 convertible string");
                    ranges.push((range_start_num, range_end_num));
                } else {
                    for range in &ranges {
                        if let Ok(value_to_test) = line.parse::<u64>() {
                            if value_to_test >= range.0 && value_to_test <= range.1 {
                                fresh_counter += 1;
                                break;
                            }
                        }
                    }
                }
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    if part == Part::Two {
        ranges = normalize_ranges(ranges);
        for range in ranges {
            fresh_counter_2 += range.1 - range.0 + 1;
        }

    }

    if part == Part::One {
        Ok(fresh_counter)
    } else {
        Ok(fresh_counter_2)
    }
}

fn main() -> io::Result<()> {
    
    let input = InputFile::Input.as_str();
    let input_test = InputFile::InputTest.as_str();

    let solution_1_test = solution(input_test, Part::One)?;
    let solution_1      = solution(input, Part::One)?;
    let solution_2_test = solution(input_test, Part::Two)?;
    let solution_2      = solution(input, Part::Two)?;

    assert_eq!(solution_1_test, 3);
    println!("{}", solution_1);
    assert_eq!(solution_1,      638);
    assert_eq!(solution_2_test, 14);
    println!("{}", solution_2);
    eprintln!("403000440680826 is too high");
    assert_eq!(solution_2, 352946349407338);
    return Ok(());

}