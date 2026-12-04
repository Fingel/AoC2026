use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let contents = contents.trim();

    let grid: Vec<Vec<char>> = contents.lines().map(|l| l.chars().collect()).collect();
    // line by line, scan until # (xy). Then scan until next #(x + n, y). Record the distance. Check if there exists
    // # at x, y+n, and x+n , y+n. If so, increment. Continue until end of file.
    let total = find_squares(grid);
    println!("{}", total);

    Ok(())
}

fn find_squares(input: Vec<Vec<char>>) -> i32 {
    println!("{:?}", input);
    let mut total = 0;
    for (line_i, line) in input.iter().enumerate() {
        for (c_i, c) in line.iter().enumerate() {
            if *c == '#' {
                let current = c_i;
                let mut next = c_i;
                while let Some(next_index) = line[next + 1..].iter().position(|c| *c == '#') {
                    next = next_index + next + 1;
                    // we have # ... # on the same line
                    let distance = next - current;
                    // now we need to search "down" this distance for each point
                    if line_i + distance >= input.len() {
                        // we would be looking past the end of the file
                        break;
                    }
                    // Check if we have corresponding bottom corners to the current 2 points
                    let sw = input[line_i + distance][current];
                    let se = input[line_i + distance][next];
                    if sw == '#' && se == '#' {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_one() {
        let map1 = r#"
        #...#
        .....
        .....
        .....
        #...#"#;
        let map2 = r#"
        .#..#
        .....
        .....
        .#..#
        ....."#;
        let map3 = r#"
        .....
        .....
        .##..
        .##..
        ....."#;
        let map4 = r#"
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#"#;
        for map in [map1, map2, map3, map4] {
            let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
            let total = find_squares(input);
            assert_eq!(total, 1);
        }
    }

    #[test]
    fn test_two() {
        let map1 = r#"
        #..#
        .##.
        .##.
        #..#"#;
        let map2 = r#"
        #...#
        .....
        ..#.#
        .....
        #.#.#"#;
        let map3 = r#"
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#"#;
        let map4 = r#"
        .##..
        .##.#
        .....
        #.##.
        ..##."#;
        for map in [map1, map2, map3, map4] {
            let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
            let total = find_squares(input);
            assert_eq!(total, 2);
        }
    }

    #[test]
    fn test_five() {
        let map = r#"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#"#;
        let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
        let total = find_squares(input);
        assert_eq!(total, 5);
    }

    #[test]
    fn test_thirty() {
        let map = r#"
        #####
        #####
        #####
        #####
        #####"#;
        let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
        let total = find_squares(input);
        assert_eq!(total, 30);
    }
}
