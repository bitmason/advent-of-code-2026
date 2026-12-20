// Advent of Code 2026
// Day 4
// Solution by Darren Stone

use std::env;
use std::fs::File;
use std::io::{self, BufRead};

fn main() {
    let filename = env::args().nth(1).unwrap_or("./input.txt".to_string());
    let mut part_1_total = 0;
    let mut part_2_input = Vec::new();
    for line in io::BufReader::new(File::open(filename).unwrap()).lines() {
        let mut barcode = line.unwrap().into_bytes();
        part_1_total += solve(&barcode[..]);
        part_2_input.append(&mut barcode);
    }
    println!("Part 1: {}", part_1_total);
    println!("Part 2: {}", solve(&part_2_input));
}

// return min instruction count to generate the barcode
fn solve(barcode: &[u8]) -> usize {
    // try filling in unknowns for a repeating pattern from length 1 till solution found
    for i_count in 1..barcode.len() {
        let mut ok = true;
        for pos in 0..i_count {
            let mut must_match = barcode[pos];
            for pos_check in ((pos + i_count)..barcode.len()).step_by(i_count) {
                if barcode[pos_check] != b'?' {
                    if must_match != b'?' {
                        if barcode[pos_check] != must_match {
                            ok = false;
                            break;
                        }
                    } else {
                        must_match = barcode[pos_check];
                    }
                }
            }
            if !ok {
                break; // this i_count is not possible
            }
        }
        if ok {
            return i_count;
        }
    }
    barcode.len() // worst case, this will always work
}
