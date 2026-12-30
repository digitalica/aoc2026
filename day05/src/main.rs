use std::collections::HashSet;
use std::fs;

#[derive(Debug)]
enum Action {
    Nop,
    Press(u32),
    Mul(u32),
    Div(u32),
    Mov { from: u32, to: u32 },
    Oct,
    Bksp,
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn parse(input: &str) -> Vec<Action> {
    let parts: Vec<String> = input
        .split_whitespace()
        .map(|p| p.replace(['[', ']'], ""))
        .collect();
    let mut result = Vec::new();
    for part in parts {
        if part == "bksp" {
            result.push(Action::Bksp);
            continue;
        }
        if part == "oct" {
            result.push(Action::Oct);
            continue;
        }
        if part.len() == 1 {
            result.push(Action::Press(part.parse::<u32>().unwrap()));
            continue;
        }
        let partchars: Vec<char> = part.chars().collect();
        if partchars[0] == '*' {
            result.push(Action::Mul(partchars[1].to_digit(10).unwrap()));
            continue;
        }
        if partchars[0] == '/' {
            result.push(Action::Div(partchars[1].to_digit(10).unwrap()));
            continue;
        }
        if partchars[1] == '-' && partchars[2] == '>' {
            result.push(Action::Mov {
                from: partchars[0].to_digit(10).unwrap(),
                to: partchars[3].to_digit(10).unwrap(),
            });
            continue;
        }
        panic!("unscpected command")
    }
    result
}

fn execute(val: u32, action: &Action) -> u32 {
    match action {
        Action::Nop => val,
        Action::Press(a) => {
            if val == 0 {
                *a
            } else {
                val * 10 + a
            }
        }
        Action::Mul(a) => val * a,
        Action::Div(a) => val / a,
        Action::Mov { from: a, to: b } => {
            let a = a.to_string();
            let b = b.to_string();
            val.to_string().replace(&a, &b).parse::<u32>().unwrap()
        }
        Action::Bksp => {
            let mut val = val.to_string();
            if val.len() == 1 {
                0_u32
            } else {
                val.pop();
                val.parse::<u32>().unwrap()
            }
        }
        Action::Oct => format!("{val:o}").parse::<u32>().unwrap(),
    }
}

fn execute3(c1: &Action, c2: &Action, c3: &Action) -> u32 {
    execute(execute(execute(0, c1), c2), c3)
}

fn part1(input: &str) -> u64 {
    let mut commands = parse(input);
    dbg!(&commands);
    // add nop, no action is an option too.
    commands.push(Action::Nop);
    let mut seen: HashSet<u32> = HashSet::new();
    for a1 in &commands {
        for a2 in &commands {
            for a3 in &commands {
                let res = execute3(a1, a2, a3);
                dbg!(&a1, &a2, &a3, &res);
                seen.insert(res);
            }
        }
    }
    seen.iter().map(|&x| u64::from(x)).sum()
}

fn part2(input: &str) -> u64 {
    let commands = parse(input);
    let mut seen: HashSet<u32> = HashSet::from([0]);
    let mut to_test: Vec<u32> = vec![0];
    while let Some(val) = to_test.pop() {
        for c in &commands {
            let r = execute(val, c);
            if r <= 9999 && seen.insert(r) {
                to_test.push(r);
            }
        }
    }

    seen.iter().map(|&x| u64::from(x)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ex_press() {
        let cmd = Action::Press(2);
        assert_eq!(execute(3, &cmd), 32);
        let cmd = Action::Press(2);
        assert_eq!(execute(0, &cmd), 2);
    }

    #[test]
    fn ex_mul() {
        let cmd = Action::Mul(2);
        assert_eq!(execute(3, &cmd), 6);
        let cmd = Action::Mul(3);
        assert_eq!(execute(0, &cmd), 0);
        let cmd = Action::Mul(3);
        assert_eq!(execute(4, &cmd), 12);
    }

    #[test]
    fn ex_div() {
        let cmd = Action::Div(2);
        assert_eq!(execute(12, &cmd), 6);
        let cmd = Action::Div(3);
        assert_eq!(execute(0, &cmd), 0);
        let cmd = Action::Div(3);
        assert_eq!(execute(10, &cmd), 3);
    }

    #[test]
    fn ex_mov() {
        let cmd = Action::Mov { from: 2, to: 4 };
        assert_eq!(execute(12, &cmd), 14);
        let cmd = Action::Mov { from: 7, to: 2 };
        assert_eq!(execute(76237, &cmd), 26232);
        let cmd = Action::Mov { from: 3, to: 6 };
        assert_eq!(execute(0, &cmd), 0);
    }

    #[test]
    fn ex_oct() {
        let cmd = Action::Oct;
        assert_eq!(execute(12, &cmd), 14);
        let cmd = Action::Oct;
        assert_eq!(execute(123, &cmd), 173);
        let cmd = Action::Oct;
        assert_eq!(execute(173, &cmd), 255);
    }

    #[test]
    fn ex_bksp() {
        let cmd = Action::Bksp;
        assert_eq!(execute(0, &cmd), 0);
        let cmd = Action::Bksp;
        assert_eq!(execute(2, &cmd), 0);
        let cmd = Action::Bksp;
        assert_eq!(execute(1234, &cmd), 123);
    }

    // Paste the example from the puzzle text here.
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
