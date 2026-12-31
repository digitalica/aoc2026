use std::{collections::HashMap, fs};

use regex::Regex;

use crate::PosInfo::Relative;

#[derive(Debug, PartialEq)]
enum PosInfo {
    Fixed {
        n: String,
        x: i32,
        y: i32,
    },
    Between {
        n: String,
        a: String,
        b: String,
    },
    Relative {
        n: String,
        dx: i32,
        dy: i32,
        b: String,
    },
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {:?}", part1(&input)); // 19379, 10762 correct
    println!("Part 2: {:?}", part2(&input));
    // part2: 18782, 10540 incorrect (averages)
}

fn parse(input: &str) -> Vec<PosInfo> {
    let re_fixed = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let re_between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();
    let re_relative = Regex::new(r"(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)").unwrap();

    let mut infos = Vec::<PosInfo>::new();
    for line in input.lines() {
        if let Some(caps) = re_fixed.captures(line) {
            infos.push(PosInfo::Fixed {
                n: caps[1].to_string(),
                x: caps[2].parse().unwrap(),
                y: caps[3].parse().unwrap(),
            });
            continue;
        }
        if let Some(caps) = re_between.captures(line) {
            infos.push(PosInfo::Between {
                n: caps[1].to_string(),
                a: caps[2].to_string(),
                b: caps[3].to_string(),
            });
            continue;
        }
        if let Some(caps) = re_relative.captures(line) {
            infos.push(PosInfo::Relative {
                n: caps[1].to_string(),
                dx: caps[2].parse().unwrap(),
                dy: caps[3].parse().unwrap(),
                b: caps[4].to_string(),
            });
            continue;
        }
        panic!("unknown line");
    }
    infos
}

fn place(infos: Vec<PosInfo>) -> HashMap<String, (i32, i32)> {
    let mut positions: HashMap<String, (i32, i32)> = HashMap::new();
    loop {
        let mut nothing_changed = true;
        for info in &infos {
            match info {
                PosInfo::Fixed { n, x, y } => {
                    if !positions.contains_key(n) {
                        positions.insert(n.clone(), (*x, *y));
                        nothing_changed = false;
                    }
                }
                PosInfo::Relative { n, dx, dy, b } => {
                    if !positions.contains_key(n) {
                        if let Some(&(x, y)) = positions.get(b) {
                            positions.insert(n.clone(), (x + dx, y + dy));
                            nothing_changed = false;
                        }
                    }
                }
                PosInfo::Between { n, a, b } => {
                    if !positions.contains_key(n) {
                        if let Some((xa, ya)) = positions.get(a) {
                            if let Some((xb, yb)) = positions.get(b) {
                                let x = (xa + xb) / 2;
                                let y = (ya + yb) / 2;
                                positions.insert(n.clone(), (x, y));
                                nothing_changed = false;
                            }
                        }
                    }
                }
            }
        }
        if nothing_changed {
            break;
        }
    }
    positions
}

fn part1(input: &str) -> (i32, i32) {
    let infos = parse(input);
    let positions = place(infos);
    *positions.get(&"SHOVEL".to_string()).unwrap()
}

// [day07/src/main.rs:143:5] min_x = 15807
// [day07/src/main.rs:143:5] max_x = 20872
// [day07/src/main.rs:144:5] min_y = 9237
// [day07/src/main.rs:144:5] max_y = 12447
// [day07/src/main.rs:146:5] s = 237


fn part2(input: &str) -> (i32, i32) {
    let infos = parse(input);
    let positions = place(infos);
    let mut max_x: i32 = i32::MIN;
    let mut min_x: i32 = i32::MAX;
    let mut max_y: i32 = i32::MIN;
    let mut min_y: i32 = i32::MAX;
    for (name, pos) in &positions {
        let x = pos.0;
        let y = pos.1;
        if x < min_x {
            min_x = x
        }
        if x > max_x {
            max_x = x
        }
        if y < min_y {
            min_y = y
        }
        if y > max_y {
            max_y = y
        }
    }
    dbg!(min_x, max_x);
    dbg!(min_y, max_y);
    let s = positions.len();
    dbg!(s);
    draw(&positions);
    *positions.get(&"SHOVEL".to_string()).unwrap()
}

/// Draws all positions to target/day07.svg. Open it in a browser, hover over a dot for its name.
fn draw(positions: &HashMap<String, (i32, i32)>) {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/day07.svg");
    let margin = 100;
    let min_x = positions.values().map(|p| p.0).min().unwrap() - margin;
    let max_x = positions.values().map(|p| p.0).max().unwrap() + margin;
    let min_y = positions.values().map(|p| p.1).min().unwrap() - margin;
    let max_y = positions.values().map(|p| p.1).max().unwrap() + margin;
    let (width, height) = (max_x - min_x, max_y - min_y);

    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='{min_x} {min_y} {width} {height}'>\n\
         <rect x='{min_x}' y='{min_y}' width='{width}' height='{height}' fill='white'/>\n"
    );
    for (name, (x, y)) in positions {
        let (color, r) = if name == "SHOVEL" {
            ("red", 30)
        } else {
            ("steelblue", 15)
        };
        svg += &format!(
            "<circle cx='{x}' cy='{y}' r='{r}' fill='{color}'><title>{name} {x},{y}</title></circle>\n"
        );
    }
    svg += "</svg>\n";
    fs::write(path, svg).unwrap();
    println!("grid drawn to {path}");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn part1_parse() {
        let info = parse(EXAMPLE);
        assert_eq!(
            info[0],
            PosInfo::Fixed {
                n: "A".to_string(),
                x: 10606,
                y: 13707
            }
        );
        assert_eq!(
            info[1],
            PosInfo::Relative {
                n: "B".to_string(),
                dx: 17,
                dy: -161,
                b: "A".to_string()
            }
        );
        assert_eq!(
            info[7],
            PosInfo::Between {
                n: "D".to_string(),
                a: "E".to_string(),
                b: "B".to_string()
            }
        );
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }

    #[test]
    fn part2_example() {
        // assert_eq!(part2(EXAMPLE), 0);
    }
}
