use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn parse_range(range: &str) -> Result<(u128, u128), &str> {
    let parts: Vec<&str> = range.trim().split('-').collect();
    
    if parts.len() != 2 {
        return Err("Invalid range format");
    }
    
    let start: u128 = parts[0].parse().map_err(|_| "Invalid start number")?;
    let end: u128 = parts[1].parse().map_err(|_| "Invalid end number")?;
    
    Ok((start, end))
}

fn split_and_check_equal(id_str: &str, n: usize) -> bool {
    let parts: Vec<&str> = id_str
        .as_bytes()
        .chunks(n)
        .map(|chunk| {
            std::str::from_utf8(chunk).unwrap()
        })
        .collect();

    parts.iter().all(|part| part == &parts[0])

}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const FILE_NAME: &str = "./input.txt";

    let mut counter_1: u128 = 0;
    let mut counter_2: u128 = 0;

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);

    let first_line = reader
        .lines()
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "File is empty"))?;

    let binding = first_line?;
    let ranges: Vec<&str> = binding.split(',').collect();

    for range in ranges.iter() {
        let (range_start, range_end): (u128, u128) = parse_range(range.trim())?;
        
        /*println!(
            "Range {}: Start = {}, End = {}", 
            index + 1, 
            range_start, 
            range_end
        );*/

        for id in range_start..range_end + 1 {
            let id_str = id.to_string();
            
            let (part1, part2) = id_str.split_at(id_str.len() / 2);
            if part1 == part2 {
                //eprintln!("found id: {}", id);
                counter_1 += id;
            }
            
            let mut id_valid = true;
            for n in 1..id_str.len() / 2 + 1 {
                if split_and_check_equal(&id_str, n) {
                    id_valid = false;
                }
            }
            if !id_valid {
                counter_2 += id;
            }
        }
    }

    println!("counter_1: {}", counter_1);
    println!("counter_2: {}", counter_2);

    Ok(())
}
