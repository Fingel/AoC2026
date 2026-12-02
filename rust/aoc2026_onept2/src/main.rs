use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let ids: Vec<i32> = contents.lines().flat_map(|id| id.parse()).collect();
    let mut lowest_nums: Vec<i32> = vec![];
    for _ in 0..3 {
        let mut min_count = usize::MAX;
        let mut min_num = i32::MAX;
        for id in ids.as_slice() {
            let count = ids
                .iter()
                .filter(|n| **n == *id && !lowest_nums.contains(n))
                .count();
            if count <= min_count && count > 0 {
                min_count = count;
                min_num = *id;
            }
        }
        lowest_nums.push(min_num);
    }
    let solution = lowest_nums
        .into_iter()
        .reduce(|acc, e| acc * e)
        .unwrap_or(0);
    assert!(solution == 294123312);
    println!("{}", solution);
    Ok(())
}
