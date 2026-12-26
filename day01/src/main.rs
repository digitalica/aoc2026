use std::collections::HashMap;
use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let lines: Vec<&str> = input.split("\n").collect();
    println!("{:?}", lines);
    let numbers: Vec<u32> = lines.iter().map(|s | s.parse::<u32>().unwrap()).collect();
    let mut counts = HashMap::new();
    for number in numbers {
        if counts.contains_key(&number) {
            *counts.get_mut(&number).unwrap() += 1;
        } else {
            counts.insert(number, 1);
        }
    }
    let mut top3 = vec![0_u32; 3];
    for (_number, count) in &counts {
        if *count>top3[0] {
            top3[0]=*count;
            top3.sort();
        }
    }
    println!("{:?}", top3);
    let mut result:u64=1;
    for (number,count) in &counts {
        if top3.contains(&count) {
            result *= *number as u64;
            println!("{}",number);
        }
    }
    result
  
}

fn part2(input: &str) -> u64 {
    let lines: Vec<&str> = input.split("\n").collect();

    let numbers: Vec<u32> = lines.iter().map(|s | s.parse::<u32>().unwrap()).collect();
    let mut counts = HashMap::new();
    for number in numbers {
        if counts.contains_key(&number) {
            *counts.get_mut(&number).unwrap() += 1;
        } else {
            counts.insert(number, 1);
        }
    }
    let mut top3 = vec![999999999_u32; 3];
    for (_number, count) in &counts {
        if *count<top3[2] {
            top3[2]=*count;
            top3.sort();
        }
    }
    println!("{:?}", top3);
    let mut result:u64=1;
    for (number,count) in &counts {
        if top3.contains(&count) {
            result *= *number as u64;
            println!("{}",number);
        }
    }
    result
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
