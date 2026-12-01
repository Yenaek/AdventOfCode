mod day01;
use std::fs::File;

use day01::day01;
fn main() {
    let input01 = File::open("01.input").unwrap();
    let result01 = day01(&input01);
    println!("{result01:?}");
}
