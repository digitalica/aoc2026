use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input)); // solution: 3492
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut steps = 0_u64;
    let mut pos = 0;
    for c in input.chars() {
        loop {
            pos = (pos + 1) % 6;
            steps += 1;
            if c == WAYPOINTS[pos] {
                break;
            }
        }
    }
    println!("{} steps for {}", steps, input);
    steps
}

fn part2(input: &str) -> u64 {
    const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut steps = 1_i64;
    let mut next_inital_step: i64 = 5;
    for step in (1..=6).rev() {
        let pos = step % 6;
        let count = input.matches(WAYPOINTS[pos]).count();
        if count == 0 {
            next_inital_step -= 1
        } else {
            steps += next_inital_step;
            next_inital_step = 5;
            steps += 6 * (count as i64 - 1);
        }
        println!("{} steps for {} x {}", steps, WAYPOINTS[pos], count);
    }
    println!("{} total steps for {}", steps, input);
    steps as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE1: &str = "roygbv";
    const EXAMPLE2: &str = "vbgyor";
    const EXAMPLE3: &str = "vvvvvv";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), 11);
        assert_eq!(part1(EXAMPLE2), 30);
        assert_eq!(part1(EXAMPLE3), 35);
    }

    const EXAMPLE4: &str = "rybryb";
    const EXAMPLE5: &str = "rvvvbg";
    const EXAMPLE6: &str = "groovyyoyo";
    const EXAMPLE7: &str = "roygbvroygbvroygbv";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE4), 32);
        assert_eq!(part2(EXAMPLE5), 33);
        assert_eq!(part2(EXAMPLE6), 55);
        assert_eq!(part2(EXAMPLE7), 103);
    }
}
