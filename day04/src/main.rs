use std::fs;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

fn instructions(code: &[char]) -> u64 {
    for l in 1..code.len() {
        let mut instructions = vec![' '; l];
        let mut completed = true;
        for i in 0..code.len() {
            // try all sizes
            let c = code[i];
            let p = i % l; // position in instructions
            if c != '?' {
                if instructions[p] == ' ' {
                    instructions[p] = c;
                } else if c != '?' && c != instructions[p] {
                    completed = false;
                    break;
                }
            }
        }
        if completed {
            return l as u64;
        }
    }
    code.len() as u64
}

fn part1(input: &str) -> u64 {
    let codes = parse(input);
    let mut total = 0_u64;
    for code in codes {
        let i_count = instructions(&code);
        dbg!(i_count);
        total += i_count;
    }
    total
}

fn part2(input: &str) -> u64 {
    let code: Vec<char> = input.lines().flat_map(|l| l.chars()).collect();
    instructions(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";


    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";



    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), 16);
    }
}
