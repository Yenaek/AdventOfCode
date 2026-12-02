use std::{fs::File, io::{BufRead, BufReader}};

#[repr(usize)]
#[derive(Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
enum Goal {
    Red = 0, 
    Orange = 1, 
    Yellow = 2, 
    Green = 3, 
    Blue = 4, 
    Violet = 5
}

impl Goal {
    fn next(&self, next: &Goal) -> usize {
        let self_val = *self as usize;
        let next_val = *next as usize;
        if self.eq(next) {
            6 
        } else if next < self {
            next_val + 6 - self_val
        } else {
            next_val - self_val
        }
    }
}

pub fn day02(input: &File) -> (i64, i64) {
    let goals = parsing(input);
    (task1(goals.clone()), task2(&mut goals.clone()))
}

fn parsing(input: &File) -> Vec<Goal> {
    let reader = BufReader::new(input);
    reader.lines()
        .next().unwrap().unwrap()
        .chars()
        .map(|c| match c {
            'r' => Goal::Red,
            'o' => Goal::Orange,
            'y' => Goal::Yellow,
            'g' => Goal::Green,
            'b' => Goal::Blue,
            'v' => Goal::Violet,
            _ => panic!("unexpected character")
        })
        .collect::<Vec<Goal>>()
}

fn task1(goals: Vec<Goal>) -> i64 {
    goals.iter().fold((0, Goal::Red), |(dist, curr), next| {
        (dist + curr.next(next), *next)
    }).0 as i64
}

fn task2(goals: &mut [Goal]) -> i64 {
    goals.sort_by(|a, b| {
        if *a == Goal::Red {
            std::cmp::Ordering::Less
        } else if *b == Goal::Red {
            std::cmp::Ordering::Greater
        } else {
            b.cmp(a)
        }
    });
    goals.iter().fold((0, Goal::Red), |(dist, curr), next| {
        (dist + curr.next(next), *next)
    }).0 as i64
}
