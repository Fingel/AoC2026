use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let contents = contents.trim();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0;
    let mut current = 0;
    for c in contents.chars() {
        let index = waypoints.iter().position(|i| c == *i).unwrap();
        if distance == 0 {
            distance += index;
            current = index;
        } else {
            if current >= index {
                let remaining = waypoints[current..].len();
                distance += remaining + index;
            } else {
                distance += waypoints[current..index].len();
            }
            current = index;
        }
        println!(
            "c={}, index={}, distance={}, current={}",
            c, index, distance, current
        );
    }
    assert!(distance == 3268);
    println!("distance: {}", distance);
    Ok(())
}
