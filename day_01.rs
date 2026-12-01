// Advent of Code 2026
// Day 1
// Solution by Darren Stone

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

// return Iterator to Reader of the lines of the file
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn main() {
    // lines to HashMap of id:count
    let mut line_count = 0;
    let mut id_count = HashMap::new();
    if let Ok(lines) = read_lines("./input.txt") {
        for line in lines.map_while(Result::ok) {
            let id: u32 = line.parse().unwrap();
            id_count.insert(id, id_count.get(&id).unwrap_or(&0) + 1);
            line_count += 1;
        }
    }
    println!("{} lines", line_count);

    println!("{} IDs", id_count.len());

    // HashMap to Vec of [id,count]
    let mut id_count_vec: Vec<(&u32, &u32)> = id_count.iter().collect();
    id_count_vec.sort_by(|a, b| a.1.cmp(b.1).reverse()); // sort descending

    println!("Most common IDs:");
    let mut product = 1;
    for i in 0..3 {
        println!(" {:?}", id_count_vec.get(i).unwrap().0);
        product *= id_count_vec.get(i).unwrap().0;
    }
    println!(" Product = {}", product);

    println!("Least common IDs:");
    product = 1;
    for i in id_count_vec.len() - 3..id_count_vec.len() {
        println!(" {:?}", id_count_vec.get(i).unwrap().0);
        product *= id_count_vec.get(i).unwrap().0;
    }
    println!(" Product = {}", product);
}
