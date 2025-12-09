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

fn distance(x1: u64, x2: u64) -> u64 {
    if x1 > x2 {
        x1 - x2
    } else {
        x2 - x1
    }
}

fn get_points_along_line(point1: &(u64, u64), point2: &(u64, u64)) -> Vec<(u64, u64)> {
    let mut return_vec: Vec<(u64, u64)> = Vec::new();
    if point1.0 == point2.0 {
        for i in point1.1..=point2.1 {
            return_vec.push((point1.0, i));
        }
    } else {
        for i in point1.0..=point2.0 {
            return_vec.push((i, point1.1));
        }
    }
    return_vec
}

fn get_points_along_rect(point_a: &(u64, u64), point_b: &(u64, u64)) -> Vec<(u64, u64)> {
    let point1 = point_a;
    let point2 = (point_a.0, point_b.1);
    let point3 = point_b;
    let point4 = (point_b.0, point_a.1);

    let mut return_vec: Vec<(u64, u64)> = Vec::new();
    eprintln!("point1: {:?}",point1);
    eprintln!("point2: {:?}",point2);
    eprintln!("point3: {:?}",point3);
    eprintln!("point4: {:?}",point4);
    let mut new_points = get_points_along_line(&point1, &point2);
    new_points.append(&mut get_points_along_line(&point2, &point3));
    new_points.append(&mut get_points_along_line(&point4, &point4));
    new_points.append(&mut get_points_along_line(&point4, &point1));
    for new_point in new_points {
        if !return_vec.contains(&new_point) {
            return_vec.push(new_point);
        }
    }
    return_vec
}

fn get_points_in_rect(point_a: &(u64, u64), point_b: &(u64, u64)) -> Vec<(u64, u64)> {
    let mut return_vec: Vec<(u64, u64)> = Vec::new();
    let mut new_points = Vec::new();
    for x in point_a.0..=point_b.0 {
        for y in point_a.1..=point_b.1 {
            new_points.push((x,y));
        }
    }
    for new_point in new_points {
        if !return_vec.contains(&new_point) {
            return_vec.push(new_point);
        }
    }
    eprintln!("get_points_in_rect");
    eprintln!("point_a: {:?}", point_a);
    eprintln!("point_b: {:?}", point_b);
    dbg!(&return_vec);
    return_vec
}

fn solution(input_file_name: &str, part: Part) -> io::Result<u64> {

    let input_file = File::open(input_file_name)?;
    let reader = BufReader::new(input_file);

    let mut points: Vec<(u64,u64)> = Vec::new();

    for line in reader.lines() {
        match line {
            Ok(line) => {
                let vars: Vec<&str> = line.split(',').collect();
                let (x,y) = (vars[0].parse().expect("u64 value"), vars[1].parse().expect("u64 value"));
                points.push((x,y));
            }
            Err(error) => {
                eprintln!("{}", error);
            }
        }
    }

    dbg!(&points);
    
    let mut legal_points: Vec<(u64, u64)> = Vec::new();
    if part == Part::Two {
        for (i, point1) in points.iter().enumerate() {
            let point2 = points[(i + 2) % points.len()];
            let new_points = get_points_in_rect(point1, &point2);
            for new_point in new_points {
                if !legal_points.contains(&new_point) {
                    legal_points.push(new_point);
                }
            }
        }
    }
    
    dbg!(&legal_points);

    let mut biggest_area: u64 = 0;

    for point1 in &points {
        'outer: for point2 in &points {
            if point1 == point2 { continue; }
            let x1 = point1.0;
            let y1 = point1.1;
            let x2 = point2.0;
            let y2 = point2.1;
            if part == Part::Two {
                let points_in_rect = get_points_along_rect(point1, point2);
                for point_in_rect in points_in_rect {
                    if !legal_points.contains(&point_in_rect) {
                        eprintln!("{:?} is not legal", point_in_rect);
                        continue 'outer;
                    } else {
                        eprintln!("{:?} is legal", point_in_rect);
                    }
                }
            }
            eprintln!("distance(x1, x2): {}", distance(x1, x2));
            eprintln!("(distance(x1, x2) + 1): {}", (distance(x1, x2) + 1));
            eprintln!("distance(y1, y2): {}", distance(y1, y2));
            eprintln!("(distance(y1, y2) + 1): {}", (distance(y1, y2) + 1));
            let area = (distance(x1, x2) + 1) * (distance(y1, y2) + 1);
            if area > biggest_area {
                eprintln!("new biggest area: {area}");
                biggest_area = area;
            }
        }
    }

    Ok(biggest_area)

}

fn main() -> io::Result<()> {
    
    let input = InputFile::Input.as_str();
    let input_test = InputFile::InputTest.as_str();

    //let solution_1_test = solution(input_test, Part::One)?;
    //println!("{}", solution_1_test);
    //assert_eq!(solution_1_test, 50);
    //let solution_1      = solution(input, Part::One)?;
    //println!("{}", solution_1);
    //assert_eq!(solution_1,      4774877510);
    
    let solution_2_test = solution(input_test, Part::Two)?;
    println!("{}", solution_2_test);
    assert_eq!(solution_2_test, 24);
    
    let solution_2      = solution(input, Part::Two)?;
    println!("{}", solution_2);
    return Ok(());
    assert_eq!(solution_2, 1);

}