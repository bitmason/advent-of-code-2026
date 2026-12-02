// Advent of Code 2026
// Day 2
// Solution by Darren Stone

use std::collections::HashMap;
use std::fs;

fn main() {
    let program: String = fs::read_to_string("input.txt").unwrap().trim().to_string();
    println!("{} instructions in program", program.len());
    let colours = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut colour_count = HashMap::from([(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]);

    let mut on_colour = 0;
    let mut part_1_distance = 0;
    for instruction in program.chars() {
        let colour: i32 = colours[&instruction];
        colour_count.insert(colour, colour_count.get(&colour).unwrap_or(&0) + 1);
        part_1_distance += distance(on_colour, colour);
        on_colour = colour;
    }
    println!("Part 1 distance: {}", part_1_distance);

    on_colour = 0;
    let mut part_2_distance = 0;
    for _i in 0..program.len() {
        let mut farthest_colour = on_colour;
        while colour_count[&farthest_colour] == 0 {
            farthest_colour = (farthest_colour + 5) % 6;
        }
        part_2_distance += distance(on_colour, farthest_colour);
        colour_count.insert(farthest_colour, colour_count[&farthest_colour] - 1);
        on_colour = farthest_colour;
    }
    println!("Part 2 distance: {}", part_2_distance);
}

fn distance(from_colour: i32, to_colour: i32) -> i32 {
    (to_colour + 5 - from_colour) % 6 + 1
}
