mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
use std::fs::File;

use day01::day01;
use day02::day02;
use day03::day03;
use day04::day04;
use day05::day05;

fn main() {
    let solvers: Vec<(u32, fn(&File) -> (i64, i64))> = vec![
        (1, day01),
        (2, day02),
        (3, day03),
        (4, day04),
        (5, day05),
    ];

    for (day, solver) in solvers {
        let path = format!("{:02}.input", day);
        if let Ok(input) = File::open(&path) {
            let result = solver(&input);
            println!("day {day}: {result:?}");
        }
    }
}
