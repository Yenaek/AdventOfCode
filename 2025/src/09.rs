use std::{cmp::{max, min}, env, fs::File, io::{BufRead, BufReader}, ops::{Index, IndexMut}};

use image::{ImageBuffer, Rgb};

#[derive(Clone, Copy)]
struct Point(i64, i64);
#[derive(Clone, Copy)]
struct Corner(Point);
#[derive(Clone, Copy)]
struct Edge {
    start: Point,
    end: Point
}

union Object {
    corner: Corner,
    edge: Edge
}

/*
impl Grid {
    fn to_img(&self) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
        let mut imgbuf = ImageBuffer::new(
            self.0[0].len() as u32,
            self.0.len() as u32);
        for (x, y, pixel) in imgbuf.enumerate_pixels_mut() {
            let color: Rgb<u8> = match self.0[y as usize][x as usize] {
                Tile::Red => image::Rgb([255, 0, 0]),
                Tile::Green => image::Rgb([0, 255, 0]),
                Tile::EdgeVert => image::Rgb([255, 255, 0]),
                Tile::EdgeHor => image::Rgb([0, 255, 255]),
                _ => image::Rgb([0, 0, 0])
            };
            *pixel = color;
        }
        imgbuf
    }
}
*/

fn main() {
    let args: Vec<String> = env::args().collect();
    let file = File::open(&args[1]).unwrap();
    let reader = BufReader::new(file);
    let lines = reader.lines()
        .map(|l| l.unwrap())
        .map(|s| {
            let (x, y) = s.split_once(",").unwrap();
            (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())
        })
        .collect::<Vec<(i64, i64)>>();

    let mut max_area = 0i64;
    let mut max_x = 0i64;
    let mut max_y = 0i64;
    for (x1, y1) in lines.iter() {
        // Part 1 calc
        for (x2, y2) in lines.iter() {
            let area = ((x1 - x2).abs() + 1) * ((y1 - y2).abs() + 1);
            if area > max_area {
                max_area = area;
            }
        }
        // Part 2 calc
        max_x = max(max_x, *x1);
        max_y = max(max_y, *y1);
    }

    let (mut prev_x, mut prev_y) = lines.iter().last().unwrap().clone();
    for (x, y) in lines.into_iter() {
        if prev_x == x {
        } else if prev_y == y {
        } else {
            unreachable!();
        }
        (prev_x, prev_y) = (x, y);
    }

    println!("Part 1: {max_area}");
}
