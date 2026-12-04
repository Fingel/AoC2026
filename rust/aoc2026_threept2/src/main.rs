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
    // let dist = Math.pow(point1.x - point2.x, 2) + Math.pow(point1.y - point2.y, 2);
    let dist = (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2);
    // dist = Math.sqrt(dist);
    dist
    // let dx = b.0.abs_diff(a.0) as i32;
    // let dy = b.1.abs_diff(a.1) as i32;
    // (dx, dy)
}

fn find_squares(input: Vec<Vec<char>>) -> i32 {
    let height = input.len() as i32;
    let width = input[0].len() as i32;
    let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();
    let mut points: Vec<(i32, i32)> = vec![];
    for (i, line) in input.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c == '#' {
                points.push((i as i32, j as i32));
            }
        }
    }
    // let points: [(i32, i32); 2] = [(1, 2), (3, 5)];
    for a in &points {
        for b in &points {
            if a == b {
                continue;
            }
            // println!("a={:?} b={:?}", a, b);
            let dx = b.0.abs_diff(a.0) as i32;
            let dy = b.1.abs_diff(a.1) as i32;
            let w = ((dy * -1), dx);
            // println!("w={:?}", w);
            let c = ((a.0 + w.0), (a.1 + w.1));
            let d = ((b.0 + w.0), (b.1 + w.1));
            // println!("c={:?} d={:?}", c, d);
            let e = ((a.0 - w.0), (a.1 - w.1));
            let f = ((b.0 - w.0), (b.1 - w.1));
            // println!("e={:?} f={:?}", e, f);
            if points.contains(&c) && points.contains(&d) {
                // NEED TO MAKE SURE NOT A RHOMBUS - make sure all points are equi-distant
                // println!("a={:?} b={:?} c={:?} d={:?} makes a square", a, b, c, d);
                let mut square: [(i32, i32); 4] = [*a, *b, c, d];
                square.sort_by(|x, y| x.partial_cmp(y).unwrap());
                if HashSet::from([*a, *b, c, d]).len() < 4 {
                    continue;
                }
                let diff1 = distance(square[0], square[3]);
                let diff2 = distance(square[2], square[1]);
                if diff1 != diff2 {
                    continue;
                }
                if square
                    .iter()
                    .all(|pt| pt.0 >= 0 && pt.0 <= width && pt.1 >= 0 && pt.1 <= height)
                    && !squares.contains(&square)
                {
                    squares.insert(square);
                }
            }
            if points.contains(&e) && points.contains(&f) {
                // println!("a={:?} b={:?} e={:?} f={:?} makes a square", a, b, e, f);
                let mut square: [(i32, i32); 4] = [*a, *b, e, f];
                square.sort_by(|x, y| x.partial_cmp(y).unwrap());
                if HashSet::from([*a, *b, c, d]).len() < 4 {
                    continue;
                }
                let diff1 = distance(square[0], square[3]);
                let diff2 = distance(square[2], square[1]);
                if diff1 != diff2 {
                    continue;
                }
                if square
                    .iter()
                    .all(|pt| pt.0 >= 0 && pt.0 <= width && pt.1 >= 0 && pt.1 <= height)
                    && !squares.contains(&square)
                {
                    squares.insert(square);
                }
            }
            // C, D or E, F are the other two possible
            // points paired with A, B that form a square.
            // Check the points to see if either exists, if so
            // push the square and increment the count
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
