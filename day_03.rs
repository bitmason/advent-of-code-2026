// Advent of Code 2026
// Day 3
// Solution by Darren Stone

use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() {
    let mut map = Vec::new();
    for line in io::BufReader::new(
        File::open(env::args().nth(1).unwrap_or("./input.txt".to_string())).unwrap(),
    )
    .lines()
    {
        map.push(line.unwrap().into_bytes());
    }
    println!("Part 1: {} squares", square_count(&map, false));
    println!("Part 2: {} squares", square_count(&map, true));
}

// NOTE: have not tested non-square maps
fn square_count(map: &Vec<Vec<u8>>, rotated: bool) -> usize {
    let map_w = map[0].len();
    let map_h = map.len();
    let mut count = 0;
    for y0 in 0..map_h {
        for x0 in 0..map_w {
            if map[y0][x0] == b'#' {
                for yoff in 0..if rotated { map_h } else { 1 } {
                    for xoff in 1..map_w {
                        let (x1, y1) = (x0 + xoff, y0 + yoff);
                        if xoff + yoff != 0 && x0 >= yoff {
                            let (x2, y2) = (x0 - yoff, y0 + xoff);
                            let (x3, y3) = (x2 + xoff, y2 + yoff);
                            if x1 < map_w
                                && y1 < map_h
                                && x2 < map_w
                                && y2 < map_h
                                && x3 < map_w
                                && y3 < map_h
                                && map[y1][x1] == b'#'
                                && map[y2][x2] == b'#'
                                && map[y3][x3] == b'#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    return count;
}
