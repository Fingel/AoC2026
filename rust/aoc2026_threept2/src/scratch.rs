fn find_next_tree(input: &Vec<Vec<char>>, start: &[usize; 2]) -> Option<[usize; 2]> {
    let mut first = true;
    for (line_i, line) in input[start[0]..].iter().enumerate() {
        if first {
            for (c_i, c) in line[start[1]..].iter().enumerate() {
                if *c == '#' {
                    return Some([start[0] + line_i, start[1] + c_i]);
                }
            }
        } else {
            for (c_i, c) in line.iter().enumerate() {
                if *c == '#' {
                    return Some([start[0] + line_i, c_i]);
                }
            }
        }
        first = false;
    }
    None
}

#[test]
fn test_next_tree() {
    let map = r#"#...
...#"#;
    let input: Vec<Vec<char>> = map.trim().lines().map(|l| l.chars().collect()).collect();
    println!("{:?}", input);
    assert_eq!(find_next_tree(&input, &[0, 1]), Some([1, 3]));
}

#[test]
fn test_next_tree_2() {
    let map = r#"#.#.
...#"#;
    let input: Vec<Vec<char>> = map.trim().lines().map(|l| l.chars().collect()).collect();
    println!("{:?}", input);
    assert_eq!(find_next_tree(&input, &[0, 1]), Some([0, 2]));
}

#[test]
fn test_next_tree_3() {
    let map = r#"....
...#
...#"#;
    let input: Vec<Vec<char>> = map.trim().lines().map(|l| l.chars().collect()).collect();
    println!("{:?}", input);
    assert_eq!(find_next_tree(&input, &[0, 0]), Some([1, 3]));
}

#[test]
fn test_next_tree_4() {
    let map = r#"....
...#
...#"#;
    let input: Vec<Vec<char>> = map.trim().lines().map(|l| l.chars().collect()).collect();
    println!("{:?}", input);
    assert_eq!(find_next_tree(&input, &[2, 0]), Some([2, 3]));
}
