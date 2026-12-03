mod day01;
mod day02;
mod day03;
use std::fs::File;

use day01::day01;
use day02::day02;
use day03::day03;

fn main() {
    let solvers: Vec<(u32, fn(&File) -> (i64, i64))> = vec![
        (1, day01),
        (2, day02),
        (3, day03),
    ];

    for (day, solver) in solvers {
        let path = format!("{:02}.input", day);
        let input = File::open(&path).unwrap();
        let result = solver(&input);
        println!("day {day}: {result:?}");
    }
}
