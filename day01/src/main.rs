use std::collections::HashMap;
use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

/// The distinct numbers, from least to most frequent.
fn by_frequency(input: &str) -> Vec<u64> {
    let mut counts: HashMap<u64, u32> = HashMap::new();
    for line in input.lines() {
        let number = line.parse().expect("each line should be a number");
        *counts.entry(number).or_default() += 1;
    }

    let mut numbers: Vec<u64> = counts.keys().copied().collect();
    numbers.sort_by_key(|n| (counts[n], *n));
    numbers
}

fn part1(input: &str) -> u64 {
    by_frequency(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> u64 {
    by_frequency(input).iter().take(3).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
