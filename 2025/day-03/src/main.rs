use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    const FILE_NAME: &str = "./input.txt";

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);

    let mut jolt_sum: i32 = 0;

    for line in reader.lines() {
        match line {
            Ok(line) => {
                let mut biggest: i32 = 0;
                for (i, char_10) in line.chars().enumerate() {
                    for (j, char_1) in line.chars().enumerate() {
                        if j <= i {continue;}
                        let digit_10: u8 = char_10 as u8 - 48;
                        let digit_1: u8 = char_1 as u8 - 48;
                        //dbg!(digit_10);
                        //dbg!(digit_1);
                        let value = (digit_10 * 10 + digit_1) as i32;
                        if value > biggest {
                            biggest = value;
                        }
                    }
                }

                //dbg!(biggest);
                jolt_sum += biggest;
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    println!("{}", jolt_sum);

    Ok(())
}
