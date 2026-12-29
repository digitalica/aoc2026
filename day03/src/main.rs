use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn part1(input: &str) -> u64 {
    let maze = parse(input);
    // dbg!(&maze);
    let max_row = maze.len();
    let max_col = maze[0].len();
    dbg!(max_row, max_col);
    let mut count = 0_u64;
    for row in 0..max_row - 1 {
        for col in 0..max_col - 1 {
            if !maze[row][col] {
                continue;
            }
            for row2 in row + 1..max_row {
                if !maze[row2][col] {
                    continue;
                }
                let col2 = col + row2 - row;
                // dbg!(row, col, row2, col2);
                if col2 < max_col && maze[row][col2] && maze[row2][col2] {
                    count += 1
                }
            }
        }
    }
    println!("{} squarez found", count);
    count
}

fn part2(input: &str) -> u64 {
    let maze = parse(input);
    // dbg!(&maze);
    let max_row = maze.len();
    let max_col = maze[0].len();
    dbg!(max_row, max_col);
    let mut count = 0_u64;
    for row in 0..max_row - 1 {
        for col in 0..max_col - 1 {
            if !maze[row][col] {
                continue;
            }
            for row2 in row + 1..max_row {
                for col2 in col..max_col {
                    if !maze[row2][col2] {
                        continue;
                    }
                    let dx = row2 - row;
                    let dy = col2 - col;

                    if !(col + dx + dy < max_col && row >= dy) {
                        continue;
                    }
                    let x3 = row - dy;
                    let y3 = col + dx;
                    let x4 = row + dx - dy;
                    let y4 = col + dx + dy;
                    if maze[x3][y3] && maze[x4][y4] {
                        count += 1;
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
