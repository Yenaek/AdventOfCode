use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

pub fn day01(input: &File) -> (i64, i64) {
    let counts = parsing(input);
    let mut input1 = counts.clone();
    let mut input2 = counts.clone();
    (task1(&mut input1), task2(&mut input2))
}

fn parsing(input: &File) -> Vec<(i64, usize)> {
    let reader = BufReader::new(input);
    let lines = reader.lines()
        .map(|l| l.unwrap())
        .map(|s| {
            let n: i64 = s.parse().unwrap();
            n
        })
        .collect::<Vec<i64>>();
    let mut kv: HashMap<i64, usize> = HashMap::new();
    for line in lines.iter() {
        let n = line.to_owned();
        if kv.contains_key(&n) {
            kv.insert(n, kv.get(&n).unwrap() + 1);
        } else {
            kv.insert(n, 1);
        }
    }
    kv.into_iter().collect::<Vec<(i64, usize)>>()
}

fn task1(vector: &mut Vec<(i64, usize)>) -> i64 {
    vector.sort_by(|b, a| { a.1.cmp(&b.1) });
    vector.iter().take(3).fold(1i64, |acc, e| { acc * e.0 })
}

fn task2(vector: &mut Vec<(i64, usize)>) -> i64 {
    vector.sort_by(|a, b| { a.1.cmp(&b.1) });
    vector.iter().take(3).fold(1i64, |acc, e| { acc * e.0 })
}
