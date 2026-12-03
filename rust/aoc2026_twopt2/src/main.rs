use std::fs::File;
use std::io::prelude::*;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let instructions = contents.trim();
    let mut new_instructions: Vec<char> = instructions.chars().collect();
    new_instructions.sort_by(|a, b| {
        let a_pos = WAYPOINTS.iter().position(|&c| c == *a);
        let b_pos = WAYPOINTS.iter().position(|&c| c == *b);
        if a_pos < b_pos {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    });
    while new_instructions.last().unwrap() == &'r' {
        new_instructions.rotate_right(1);
    }
    let final_instructions: String = new_instructions.iter().collect();
    let distance = get_distance(&final_instructions);
    assert!(distance == 5575);
    println!("distance: {}", distance);
    Ok(())
}

fn get_distance(instructions: &str) -> usize {
    let mut distance = 0;
    let mut current = 0;
    for c in instructions.chars() {
        let index = WAYPOINTS.iter().position(|i| c == *i).unwrap();
        if current >= index {
            let remaining = WAYPOINTS[current..].len();
            distance += remaining + index;
        } else {
            distance += WAYPOINTS[current..index].len();
        }
        current = index;
    }
    distance
}
