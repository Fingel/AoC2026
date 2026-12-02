use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut ids: Vec<i32> = contents.lines().flat_map(|id| id.parse()).collect();
    ids.sort();
    let mut highest_nums: Vec<i32> = vec![];
    for _ in 0..3 {
        let mut max_count = 0;
        let mut max_num = 0;
        for id in ids.as_slice() {
            let count = ids
                .iter()
                .filter(|n| **n == *id && !highest_nums.contains(n))
                .count();
            if count >= max_count {
                max_count = count;
                max_num = *id;
            }
        }
        highest_nums.push(max_num);
    }
    let solution = highest_nums
        .into_iter()
        .reduce(|acc, e| acc * e)
        .unwrap_or(0);
    assert!(solution == 64195560);
    println!("{}", solution);
    Ok(())
}
