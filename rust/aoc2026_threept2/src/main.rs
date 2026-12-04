use std::collections::HashSet;
use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let contents = contents.trim();
    let grid: Vec<Vec<char>> = contents.lines().map(|l| l.chars().collect()).collect();
    let total = find_squares(grid);
    println!("{}", total);

    Ok(())
}

fn distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
}

fn find_squares(input: Vec<Vec<char>>) -> i32 {
    let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();
    let mut points: Vec<(i32, i32)> = vec![];
    for (i, line) in input.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c == '#' {
                points.push((i as i32, j as i32));
            }
        }
    }
    for (i, a) in points.iter().enumerate() {
        for b in &points[i..] {
            if a == b {
                continue;
            }
            let dx = b.0.abs_diff(a.0) as i32;
            let dy = b.1.abs_diff(a.1) as i32;
            let w = (-dy, dx);
            let c = ((a.0 + w.0), (a.1 + w.1));
            let d = ((b.0 + w.0), (b.1 + w.1));
            let e = ((a.0 - w.0), (a.1 - w.1));
            let f = ((b.0 - w.0), (b.1 - w.1));
            let mut squares_to_check = vec![];
            if points.contains(&c) && points.contains(&d) {
                // This is one possible square
                let square: [(i32, i32); 4] = [*a, *b, c, d];
                squares_to_check.push(square);
            }
            if points.contains(&e) && points.contains(&f) {
                // This is the other possible square
                let square: [(i32, i32); 4] = [*a, *b, e, f];
                squares_to_check.push(square);
            }
            for mut square in squares_to_check {
                square.sort_by(|x, y| x.partial_cmp(y).unwrap()); // makes us able to compare
                if HashSet::from(square).len() < 4 {
                    continue; // if the points aren't unique, this isn't a real square
                }
                // Check the diagonals to make sure this isn't a rhombus
                let diff1 = distance(square[0], square[3]);
                let diff2 = distance(square[2], square[1]);
                if diff1 != diff2 {
                    continue;
                }
                squares.insert(square);
            }
        }
    }
    println!("{:?}", squares);
    squares.len() as i32
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_one() {
        let map1 = r#"#...#
.....
.....
.....
#...#"#;
        let map2 = r#".#...
....#
.....
#....
...#."#;
        let map3 = r#"..#..
.....
#...#
.....
..#.."#;
        let map4 = r#"....#..
.......
#......
.......
......#
.......
..#...."#;
        for (i, map) in [map1, map2, map3, map4].iter().enumerate() {
            println!("map {}\n{}", i, map);
            let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
            let total = find_squares(input);
            assert_eq!(total, 1);
        }
    }

    #[test]
    fn test_six() {
        let map1 = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"#;
        let map2 = r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."#;
        for (i, map) in [map1, map2].iter().enumerate() {
            println!("map {}\n{}", i, map);
            let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
            let total = find_squares(input);
            assert_eq!(total, 6);
        }
    }

    #[test]
    fn test_five() {
        let map = r#"#.###
.##.#
##.##
.#.#.
.##.#"#;
        println!("map 0\n{}", map);
        let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
        let total = find_squares(input);
        assert_eq!(total, 5);
    }

    #[test]
    fn test_196() {
        let map = r#"#######
#######
#######
#######
#######
#######
#######"#;
        println!("map 0\n{}", map);
        let input: Vec<Vec<char>> = map.lines().map(|l| l.chars().collect()).collect();
        let total = find_squares(input);
        assert_eq!(total, 196);
    }
}
