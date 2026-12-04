use std::{fs::File, io::{BufRead, BufReader}, iter::zip};
use itertools::{Itertools, repeat_n};

#[derive(Eq, PartialEq, Ord, PartialOrd, Clone, Copy, Debug, Hash)]
enum Stripe {
    Red, 
    Orange, 
    Yellow, 
    Green, 
    Blue, 
    Violet,
    Unknown,
}

impl Stripe {
    fn matches(&self, other: &Stripe) -> bool {
        self.eq(other) || self.eq(&Stripe::Unknown) || other.eq(&Stripe::Unknown)
    }
}

trait StripeSlice {
    fn matches(&self, other: &[Stripe]) -> bool;
    
}

impl StripeSlice for [Stripe] {
    fn matches(&self, other: &[Stripe]) -> bool {
        zip(self, other).all(|(a, b)| a.matches(b))
    }
}

pub fn day04(input: &File) -> (i64, i64) {
    let barcodes = parsing(input);
    (task1(barcodes.clone()), task2(barcodes.clone()))
}

fn parsing(input: &File) -> Vec<Vec<Stripe>> {
    let reader = BufReader::new(input);
    reader.lines().into_iter()
        .map(|l| l.unwrap())
        .map(|l| l.chars()
            .map(|c| match c {
                'r' => Stripe::Red,
                'o' => Stripe::Orange,
                'y' => Stripe::Yellow,
                'g' => Stripe::Green,
                'b' => Stripe::Blue,
                'v' => Stripe::Violet,
                _ => Stripe::Unknown
            })
            .collect())
        .collect()
}

fn task1(barcodes: Vec<Vec<Stripe>>) -> i64 {
    barcodes.iter()
        .fold(0i64, |acc, barcode| {
            acc + 'cost: {
                let stripes = barcode.iter().fold(vec![], |mut acc, stripe| {
                    if !Stripe::Unknown.eq(stripe) && !acc.contains(stripe) {
                        acc.push(*stripe);
                    }
                    acc
                });
                if stripes.len() <= 1 {
                    1
                } else {
                    let combs = (stripes.len()..=barcode.len())
                        .flat_map(|n| {
                            repeat_n(stripes.iter(), n)
                                .multi_cartesian_product()
                        })
                        .collect::<Vec<Vec<&Stripe>>>();
                    for comb in combs.iter() {
                        let rep = (barcode.len() as f64 / comb.len() as f64).ceil() as usize;
                        if zip(comb.repeat(rep), barcode).fold(true, |acc, (a, b)| acc && a.matches(b)) {
                            break 'cost comb.len() as i64;
                        }
                    }
                    0
                }
            }
        })
}

fn task2(barcodes: Vec<Vec<Stripe>>) -> i64 {
    let barcode = barcodes.iter().flatten().copied().collect::<Vec<Stripe>>();
    for n in 1..=barcode.len() {
        let chunks = barcode
            .chunks(n)
            .collect::<Vec<_>>();
        let min = (0..n)
            .map(|m| chunks.iter()
            .fold(Some(Stripe::Unknown), |acc, chunk| {
                if m >= chunk.len() {
                    return acc;
                }
                match acc {
                    Some(r) => match chunk[m] {
                            Stripe::Unknown => acc,
                            s => if r.matches(&s) { Some(s) } else { None }
                        },
                    None => None
                }
            }))
            .collect::<Vec<Option<Stripe>>>();
        if min.iter().fold(true, |acc, s| acc && s.is_some()) {
            return n as i64;
        }
    }
    0
}
