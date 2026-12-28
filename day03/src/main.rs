use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let mut maze = vec![vec![false; 0]; 0];
    let lines = input.lines();
    for line in lines {
        maze.push(line.chars().map(|c| c == '#').collect())
    }
    // dbg!(&maze);
    let maxx = maze.len();
    let maxy = maze[0].len();
    dbg!(maxx, maxy);
    let mut count = 0_u64;
    for x in 0..maxx - 1 {
        for y in 0..maxy - 1 {
            if maze[x][y] {
                for x2 in x + 1..maxx {
                    if maze[x2][y] {
                        let y2 = y + x2 - x;
                        // dbg!(x, y, x2, y2);
                        if y2 < maxy && maze[x][y2] && maze[x2][y2] {
                            count += 1
                        }
                    }
                }
            }
        }
    }
    println!("{} squarez found", count);
    count
}

fn part2(input: &str) -> u64 {
    let mut maze = vec![vec![false; 0]; 0];
    let lines = input.lines();
    for line in lines {
        maze.push(line.chars().map(|c| c == '#').collect())
    }
    // dbg!(&maze);
    let maxx = maze.len();
    let maxy = maze[0].len();
    dbg!(maxx, maxy);
    let mut count = 0_u64;
    for x in 0..maxx - 1 {
        for y in 0..maxy - 1 {
            if maze[x][y] {
                for x2 in x + 1..maxx {
                    for y2 in y..maxy {
                        if maze[x2][y2] {
                            if x2 >= x && y2 >= y {
                                let dx = x2 - x;
                                let dy = y2 - y;
                                if y + dx + dy < maxy && x >= dy {
                                    let x3 = x - dy;
                                    let y3 = y + dx;
                                    let x4 = x + dx - dy;
                                    let y4 = y + dx + dy;
                                    if maze[x3][y3] && maze[x4][y4] {
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{} squarez found", count);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.

    const EXAMPLE1_1A: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE1_1B: &str = ".#..#
.....
.....
.#..#
.....";

    const EXAMPLE1_1C: &str = ".....
.....
.##..
.##..
.....";

    const EXAMPLE1_1D: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE1_2A: &str = "#..#
.##.
.##.
#..#";
    const EXAMPLE1_2B: &str = "#...#
.....
..#.#
.....
#.#.#";
    const EXAMPLE1_2C: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE1_2D: &str = ".##..
.##.#
.....
#.##.
..##.";

    const EXAMPLE1_5: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE1_30: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1_1A), 1);
        assert_eq!(part1(EXAMPLE1_1B), 1);
        assert_eq!(part1(EXAMPLE1_1C), 1);
        assert_eq!(part1(EXAMPLE1_1D), 1);

        assert_eq!(part1(EXAMPLE1_2A), 2);
        assert_eq!(part1(EXAMPLE1_2B), 2);
        assert_eq!(part1(EXAMPLE1_2C), 2);
        assert_eq!(part1(EXAMPLE1_2D), 2);

        assert_eq!(part1(EXAMPLE1_5), 5);

        assert_eq!(part1(EXAMPLE1_30), 30);
    }

    const EXAMPLE2_1A: &str = "#...#
.....
.....
.....
#...#";

    const EXAMPLE2_1B: &str = ".#...
....#
.....
#....
...#.";

    const EXAMPLE2_1C: &str = "..#..
.....
#...#
.....
..#..";

    const EXAMPLE2_1D: &str = "....#..
.......
#......
.......
......#
.......
..#....";

    const EXAMPLE2_6A: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const EXAMPLE2_6B: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const EXAMPLE2_5: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE2_196: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2_1A), 1);
        assert_eq!(part2(EXAMPLE2_1B), 1);
        assert_eq!(part2(EXAMPLE2_1C), 1);
        assert_eq!(part2(EXAMPLE2_1D), 1);

        assert_eq!(part2(EXAMPLE2_6A), 6);
        assert_eq!(part2(EXAMPLE2_6B), 6);

        assert_eq!(part2(EXAMPLE2_5), 5);

        assert_eq!(part2(EXAMPLE2_196), 196);
    }
}
