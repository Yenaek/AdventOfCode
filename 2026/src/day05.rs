use std::{fs::File, io::{BufRead, BufReader}};

use itertools::Itertools;

#[derive(Debug, Clone)]
enum Command {
    Concat(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct,
    Backspace,
}

trait CommandTrait {
    fn apply(&self, command: &Command) -> i64;
}

impl CommandTrait for i64 {
    fn apply(&self, command: &Command) -> i64 {
        let output = match command {
            Command::Concat(n) => self*10 + n,
            Command::Multiply(n) => self*n,
            Command::Divide(n) => (*self as f64 / *n as f64).floor() as i64,
            Command::Replace(n, m) => {
                self.to_string()
                    .replace(&n.to_string(), &m.to_string())
                    .parse()
                    .unwrap()
            },
            Command::Oct => {
                let mut out = 0i64;
                let mut n = *self as f64;
                let max_p = (*self as f64).log(8f64).floor() as u32;
                for p in (0..=max_p).rev() {
                    let a = (n / (8i64.pow(p) as f64)).floor();
                    let r = n - (a * (8i64.pow(p) as f64));
                    out *= 10;
                    out += a as i64;
                    n = r;
                } 
                out
            },
            Command::Backspace => (*self as f64 / 10f64).floor() as i64
        };
        if output > 9999 {
            *self
        } else {
            output
        }
    }
}


pub fn day05(input: &File) -> (i64, i64) {
    let buttons = parsing(input);
    (task1(buttons.clone()), task2(buttons.clone()))
}

fn parsing(input: &File) -> Vec<Command> {
    let reader = BufReader::new(input);
    reader.lines().into_iter()
        .map(|l| l.unwrap())
        .next().unwrap()
        .split_whitespace()
        .map(|button| {
            let inner = button
                .strip_prefix('[').unwrap()
                .strip_suffix(']').unwrap();
            match inner {
                "bksp" => Command::Backspace,
                "oct" => Command::Oct,
                _ if inner.starts_with('*') => {
                    let n = inner[1..].parse().unwrap();
                    Command::Multiply(n)
                },
                _ if inner.starts_with('/') => {
                    let n = inner[1..].parse().unwrap();
                    Command::Divide(n)
                },
                _ if inner.contains("->") => {
                    let (n, m) = inner.split_once("->").unwrap();
                    let (n, m) = (n.parse().unwrap(), m.parse().unwrap());
                    Command::Replace(n, m)
                },
                _ => {
                    let n = inner.parse().unwrap();
                    Command::Concat(n)
                }
            }
        })
        .collect()
}

fn apply_sequences_n(buttons: Vec<Command>, length: usize) -> Vec<i64> {
    std::iter::repeat(buttons.iter())
        .take(length)
        .multi_cartesian_product()
        .map(|sequence| {
            sequence.iter().fold(0i64, |acc, command| {
                acc.apply(command)
            })
        })
        .unique()
        .collect::<Vec<i64>>()
}

fn task1(buttons: Vec<Command>) -> i64 {
    (1..=3).flat_map(|n| {
        apply_sequences_n(buttons.clone(), n)
    })
    .unique()
    .sum()
}

fn task2(buttons: Vec<Command>) -> i64 {
    let mut reachables = vec![0];
    let mut prev = 0;
    loop {
        reachables.append(&mut {
            reachables.iter().flat_map(|n| {
                buttons.iter().map(|command| n.apply(command))
            })
            .collect()
        });  
        reachables = reachables.iter().unique().copied().collect();
        // could sort out only new elements that were found, since old ones dont need recalculation
        let curr = reachables.iter().sum();
        if prev == curr {
            return curr;
        } else {
            prev = curr;
        }
    }
}
