use std::collections::HashSet;
use std::fs;

#[derive(Debug)]
enum Action {
    Nop,
    Press,
    Mul,
    Div,
    Mov,
    Oct,
    Bksp,
}

#[derive(Debug)]
struct Cmd {
    action: Action,
    a: Option<u32>,
    b: Option<u32>,
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn parse(input: &str) -> Vec<Cmd> {
    let parts: Vec<String> = input
        .split_whitespace()
        .map(|p| p.replace(['[', ']'], ""))
        .collect();
    let mut result = Vec::new();
    for part in parts {
        if part == "bksp" {
            result.push(Cmd {
                action: Action::Bksp,
                a: None,
                b: None,
            });
            continue;
        }
        if part == "oct" {
            result.push(Cmd {
                action: Action::Oct,
                a: None,
                b: None,
            });
            continue;
        }
        if part.len() == 1 {
            result.push(Cmd {
                action: Action::Press,
                a: Some(part.parse::<u32>().unwrap()),
                b: None,
            });
            continue;
        }
        let partchars: Vec<char> = part.chars().collect();
        if partchars[0] == '*' {
            result.push(Cmd {
                action: Action::Mul,
                a: Some(partchars[1].to_digit(10).unwrap()),
                b: None,
            });
            continue;
        }
        if partchars[0] == '/' {
            result.push(Cmd {
                action: Action::Div,
                a: Some(partchars[1].to_digit(10).unwrap()),
                b: None,
            });
            continue;
        }
        if partchars[1] == '-' && partchars[2] == '>' {
            result.push(Cmd {
                action: Action::Mov,
                a: Some(partchars[0].to_digit(10).unwrap()),
                b: Some(partchars[3].to_digit(10).unwrap()),
            });
            continue;
        }
        panic!("unscpected command")
    }
    result
}

fn execute(val: String, c: &Cmd) -> String {
    let action = &c.action;
    match action {
        Action::Nop => {
            return val;
        }
        Action::Press => {
            let a = c.a.expect("missing field a").to_string();
            if val == "0" {
                return a;
            } else {
                return val + &a;
            }
        }
        Action::Mul => {
            let v = val.parse::<u32>().unwrap();
            let a = c.a.expect("missing field a");
            let r = v * a;
            return r.to_string();
        }
        Action::Div => {
            let v = val.parse::<u32>().unwrap();
            let a = c.a.expect("missing field a");
            let r = v / a;
            return r.to_string();
        }
        Action::Mov => {
            let a = c.a.expect("missing field a").to_string();
            let b = c.b.expect("missing field b").to_string();
            return val.replace(&a, &b);
        }
        Action::Bksp => {
            if val.len() == 1 {
                return val;
            } else {
                let mut res = val;
                res.pop();
                return res;
            }
        }
        Action::Oct => {
            let n = val.parse::<u32>().unwrap();
            return format!("{n:o}");
        }
    }
}

fn execute3(c1: &Cmd, c2: &Cmd, c3: &Cmd) -> u32 {
    let mut val = String::from("0");
    val = execute(val, c1);
    val = execute(val, c2);
    val = execute(val, c3);
    val.parse::<u32>().unwrap()
}

fn part1(input: &str) -> u64 {
    let mut commands = parse(input);
    dbg!(&commands);
    // add nop, no action is an option too.
    commands.push(Cmd {
        action: Action::Nop,
        a: None,
        b: None,
    });
    let mut seen: HashSet<u32> = HashSet::new();
    for c1 in &commands {
        for c2 in &commands {
            for c3 in &commands {
                let res = execute3(&c1, &c2, &c3);
                dbg!(&c1, &c2, &c3, &res);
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
            let r = execute(val.to_string(), c).parse::<u32>().unwrap();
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
        let val = String::from("3");
        let cmd = Cmd {
            action: Action::Press,
            a: Some(2),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "32");
        let val = String::from("0");
        let cmd = Cmd {
            action: Action::Press,
            a: Some(2),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "2");
    }

    #[test]
    fn ex_mul() {
        let val = String::from("3");
        let cmd = Cmd {
            action: Action::Mul,
            a: Some(2),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "6");
        let val = String::from("0");
        let cmd = Cmd {
            action: Action::Mul,
            a: Some(3),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "0");
        let val = String::from("4");
        let cmd = Cmd {
            action: Action::Mul,
            a: Some(3),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "12");
    }

    #[test]
    fn ex_div() {
        let val = String::from("12");
        let cmd = Cmd {
            action: Action::Div,
            a: Some(2),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "6");
        let val = String::from("0");
        let cmd = Cmd {
            action: Action::Div,
            a: Some(3),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "0");
        let val = String::from("10");
        let cmd = Cmd {
            action: Action::Div,
            a: Some(3),
            b: None,
        };
        assert_eq!(execute(val, &cmd), "3");
    }

    #[test]
    fn ex_mov() {
        let val = String::from("12");
        let cmd = Cmd {
            action: Action::Mov,
            a: Some(2),
            b: Some(4),
        };
        assert_eq!(execute(val, &cmd), "14");
        let val = String::from("76237");
        let cmd = Cmd {
            action: Action::Mov,
            a: Some(7),
            b: Some(2),
        };
        assert_eq!(execute(val, &cmd), "26232");
        let val = String::from("0");
        let cmd = Cmd {
            action: Action::Mov,
            a: Some(3),
            b: Some(6),
        };
        assert_eq!(execute(val, &cmd), "0");
    }

    #[test]
    fn ex_oct() {
        let val = String::from("12");
        let cmd = Cmd {
            action: Action::Oct,
            a: None,
            b: None,
        };
        assert_eq!(execute(val, &cmd), "14");
        let val = String::from("123");
        let cmd = Cmd {
            action: Action::Oct,
            a: None,
            b: None,
        };
        assert_eq!(execute(val, &cmd), "173");
        let val = String::from("173");
        let cmd = Cmd {
            action: Action::Oct,
            a: None,
            b: None,
        };
        assert_eq!(execute(val, &cmd), "255");
    }

    #[test]
    fn ex_bksp() {
        let val = String::from("0");
        let cmd = Cmd {
            action: Action::Bksp,
            a: None,
            b: None,
        };
        assert_eq!(execute(val, &cmd), "0");
        let val = String::from("1234");
        let cmd = Cmd {
            action: Action::Bksp,
            a: None,
            b: None,
        };
        assert_eq!(execute(val, &cmd), "123");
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
