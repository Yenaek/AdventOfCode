use std::{fs::File, io::{BufRead, BufReader}, iter::zip};


pub fn day03(input: &File) -> (i64, i64) {
    let forest = parsing(input);
    (task1(forest.clone()), task2(forest.clone()))
}

fn parsing(input: &File) -> Vec<Vec<bool>> {
    let reader = BufReader::new(input);
    reader.lines()
        .map(|l| l.unwrap())
        .map(|l| l.chars()
            .map(|c| { matches!(c, '#') })     
            .collect::<_>()
        )
        .collect::<_>()
}

fn task1(forest: Vec<Vec<bool>>) -> i64 {
    let mut squares_cnt = 0;
    for (ri, row) in forest.iter().enumerate() {
        let mut row_candidates: Vec<(usize, usize)> = Vec::new();
        for (i, curr) in row.iter().enumerate() {
            if *curr {
                for (j, other) in row[i+1..].iter().enumerate() {
                    if *other {
                        row_candidates.push((i, i+1 + j));
                    }
                }
            }
        }
        
        for (ci, cj) in row_candidates.iter() {
            let dist = cj - ci;
            if ri + dist < forest.len() {
                if forest[ri + dist][*ci] && forest[ri + dist][*cj] {
                    squares_cnt += 1;
                }
            }
        }
    }
    squares_cnt
}

fn task2(forest: Vec<Vec<bool>>) -> i64 {
    let mut squares_cnt = 0;
    let directions = (1..forest.len()).flat_map(|size| {
        zip( vec![size; size+1], 0..size)
            .map(|(a, b)| (a-b, b))
            .map(|(a, b)| (a as isize, b as isize))
        })  
        .collect::<Vec<(isize, isize)>>();

    let check = |ri: isize, ci: isize| -> bool {
        usize::try_from(ri).ok()
            .zip(usize::try_from(ci).ok())
            .and_then(|(ri, ci)| forest.get(ri)?.get(ci)).copied()
            .unwrap_or(false)
    };

    for (ri, row) in forest.iter().enumerate() {
        let ri = ri as isize;
        for (ci, col) in row.iter().enumerate() {
            let ci = ci as isize;
            if *col {
                squares_cnt += directions.iter().fold(0, |acc, (dx, dy)| {
                    if check(ri + dx,ci + dy) 
                        && check(ri - dy, ci + dx) 
                        && check(ri + dx - dy, ci + dx + dy) {
                        acc + 1
                    } else {
                        acc
                    }
                })
            }
        }
    }
    squares_cnt
}
