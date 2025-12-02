use std::fs::File;
use std::io::{self, BufRead, BufReader};

#[derive(PartialEq)]
enum Direction{
    Left,
    Right,
}
struct Dial{
    position: i32,
}

impl Dial {
    fn turn(&mut self, direction: Direction, amount: i32) -> i32 {
        let mut how_many_zeroes_passed: i32 = 0;

        for tick in 0..amount {
            match direction {
                Direction::Left => {
                    self.position -= 1;
                }
                Direction::Right => {
                    self.position += 1;
                }
            }

            if self.position % 100 == 0 && tick < amount - 1 {
                how_many_zeroes_passed += 1;
            }
        }

        self.position = self.position + 10000;
        self.position = self.position % 100;

        how_many_zeroes_passed
    }
}

fn parse_line(line: &str) -> (Direction, i32) {
    let dir_char = line.chars().nth(0);
    let direction: Direction;
    match dir_char {
        Some('L') => {direction = Direction::Left;},
        Some('R') => {direction = Direction::Right;},
        None => {return (Direction::Left, 0);},
        _ => {return (Direction::Left, 0);},
    }
    //eprintln!(" {} ", line);
    let amount: i32 = line[1..].parse::<i32>().map_err(|e| {
        format!("Failed to parse remaining string to i32: {}", e)
    }).expect("valid i32");
    (direction, amount)
}

fn main() -> io::Result<()> {

    const FILE_NAME: &str = "./input.txt";

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);
    
    let mut counter_part_one = 0;
    let mut counter_part_two = 0;

    let mut dial = Dial {
        position: 50,
    };

    for line in reader.lines() {

        match line {
            Ok(content) => {
                let (direction, amount) = parse_line(&content);
                counter_part_two += dial.turn(direction, amount);
                if dial.position == 0 {
                    counter_part_one += 1;
                    counter_part_two += 1;
                }
                //eprintln!(" ---> <{}>", dial.position);
            }
            Err(e) => {
                eprintln!("Error reading line: {}", e);
            }
        }
        //eprintln!("counter_part_one: {}", counter_part_one);
        //eprintln!("counter_part_two: {}", counter_part_two);
    }

    println!("counter_part_one: {}", counter_part_one);
    println!("counter_part_two: {}", counter_part_two);
    
    Ok(())
}
