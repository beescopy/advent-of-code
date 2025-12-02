use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const FILE_NAME: &str = "./input.txt";

    let file = File::open(FILE_NAME)?;
    let reader = BufReader::new(file);
    let mut total_wrap_sum = 0;
    let mut total_ribbon_sum = 0;

    for line in reader.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split('x').collect();
        
        if parts.len() == 3 {
            let (w, h, l): (i32, i32, i32) = (parts[0].parse()?, parts[1].parse()?, parts[2].parse()?);
            
            let area = 2 * (w*h + h*l + w*l);
            let smallest_side = *[w * h, h * l, w * l].iter().min().unwrap();
            total_wrap_sum +=  area + smallest_side;
            total_ribbon_sum += w*h*l + 2*w + 2*h + 2*l - 2 * *[w, h, l].iter().max().unwrap();

        } else {
            println!("not three parts: {}", parts.len());
        }
    }

    println!("total_wrap_sum: {}", total_wrap_sum);
    println!("total_ribbon_sum: {}", total_ribbon_sum);

    Ok(())
}
