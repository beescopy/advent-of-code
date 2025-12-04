use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    const FILE_NAME: &str = "./input.txt";

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        match line {
            Ok(line) => {
                todo!();
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    Ok(())
}
