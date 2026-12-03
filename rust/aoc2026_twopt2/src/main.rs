use std::fs::File;
use std::io::prelude::*;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut instructions: Vec<char> = contents.trim().chars().collect();
    instructions.sort_by(|a, b| {
        if distance(*a, *b) < distance(*b, *a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Less
        }
    });
    while instructions.last().unwrap() == &'r' {
        instructions.rotate_right(1);
    }
    println!("{:?}", instructions);
    let final_instructions: String = instructions.iter().collect();
    let distance = total_distance(&final_instructions);
    assert_eq!(distance, 5575);
    println!("distance: {}", distance);
    Ok(())
}

fn total_distance(instructions: &str) -> usize {
    let mut total_distance = 0;
    let mut current = 'r';
    for c in instructions.chars() {
        total_distance += distance(current, c);
        current = c;
    }
    total_distance
}

fn distance(from: char, to: char) -> usize {
    let from_pos = WAYPOINTS.iter().position(|&c| c == from).unwrap();
    let to_pos = WAYPOINTS.iter().position(|&c| c == to).unwrap();
    if to_pos > from_pos {
        to_pos - from_pos
    } else {
        (WAYPOINTS.len() - from_pos) + to_pos
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_distance() {
        let from = 'r';
        let to = 'r';
        assert_eq!(distance(from, to), 6);

        let to = 'y';
        assert_eq!(distance(from, to), 2);

        let from = 'g';
        let to = 'r';
        assert_eq!(distance(from, to), 3);

        let from = 'y';
        let to = 'o';
        assert_eq!(distance(from, to), 5);
    }
}
