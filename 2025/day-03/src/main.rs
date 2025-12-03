use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    const FILE_NAME: &str = "./input.txt";

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);

    let mut jolt_sum: i128 = 0;

    for line in reader.lines() {
        match line {
            Ok(line) => {
                let mut biggest: i128 = 0;
                for (i, char_100000000000) in line.chars().enumerate() {
                    //eprintln!("running loop i");
                    for (j, char_10000000000) in line.chars().enumerate() {
                        //eprintln!("running loop j");
                        for (k, char_1000000000) in line.chars().enumerate() {
                            //eprintln!("running loop k");
                            for (l, char_100000000) in line.chars().enumerate() {
                                //eprintln!("running loop l");
                                for (m, char_10000000) in line.chars().enumerate() {
                                    //eprintln!("running loop m");
                                    for (n, char_1000000) in line.chars().enumerate() {
                                        //eprintln!("running loop n");
                                        for (o, char_100000) in line.chars().enumerate() {
                                            //eprintln!("running loop o");
                                            for (p, char_10000) in line.chars().enumerate() {
                                                //eprintln!("running loop p");
                                                for (q, char_1000) in line.chars().enumerate() {
                                                    //eprintln!("running loop q");
                                                    for (r, char_100) in line.chars().enumerate() {
                                                        //eprintln!("running loop r");
                                                        for (s, char_10) in line.chars().enumerate() {
                                                            //eprintln!("running loop s");
                                                            for (t, char_1) in line.chars().enumerate() {
                                                                //eprintln!("running loop t");
                                                                if t <= s || s <= r || r <= q || q <= p || p <= o || o <= n || n <= m || m <= l || l <= k || k <= j || j <= i {continue;}
                                                                eprintln!("calculating value");
                                                                let digit_100000000000: u128 = char_100000000000 as u128 - 48;
                                                                let digit_10000000000: u128 = char_10000000000 as u128 - 48;
                                                                let digit_1000000000: u128 = char_1000000000 as u128 - 48;
                                                                let digit_100000000: u128 = char_100000000 as u128 - 48;
                                                                let digit_10000000: u128 = char_10000000 as u128 - 48;
                                                                let digit_1000000: u128 = char_1000000 as u128 - 48;
                                                                let digit_100000: u128 = char_100000 as u128 - 48;
                                                                let digit_10000: u128 = char_10000 as u128 - 48;
                                                                let digit_1000: u128 = char_1000 as u128 - 48;
                                                                let digit_100: u128 = char_100 as u128 - 48;
                                                                let digit_10: u128 = char_10 as u128 - 48;
                                                                let digit_1: u128 = char_1 as u128 - 48;
                                                                let value: i128 = (digit_100000000000 * 100000000000 + digit_10000000000 * 10000000000 + digit_1000000000 * 1000000000 + digit_100000000 * 100000000 + digit_10000000 * 10000000 + digit_1000000 * 1000000 + digit_100000 * 100000 + digit_10000 * 10000 + digit_1000 * 1000 + digit_100 * 100 + digit_10 * 10 + digit_1) as i128;
                                                                eprintln!("{}", value);
                                                                if value > biggest {
                                                                    biggest = value;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                dbg!(biggest);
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
