use std::fs;

use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, Default)]
struct Lights {
    links: HashMap<u32, HashSet<u32>>,
}

impl Lights {
    // fn add_node(&mut self, n: u32) {
    //     self.links.entry(n).or_insert(HashSet::new());
    // }

    fn remove_node(&mut self, n: u32) {
        // remove links
        let neighbors = self.links[&n].clone();
        for neighbor in neighbors {
            self.links.get_mut(&neighbor).unwrap().remove(&n);
        }
        self.links.remove(&n);
    }

    fn add_link(&mut self, n1: u32, n2: u32) {
        // add link and reverse
        self.links.entry(n1).or_default().insert(n2);
        self.links.entry(n2).or_default().insert(n1);
    }

    fn node_count(&self) -> usize {
        self.links.len()
    }

    // remove outer nodes (with least connections)
    fn shrink(&mut self) {
        let mut min = usize::MAX;
        let mut nodes_to_remove: Vec<u32> = Vec::new();
        // find nodes to remove
        for (&node, links_list) in &self.links {
            if links_list.len() > min {
                continue;
            }
            if links_list.len() < min {
                nodes_to_remove = vec![node];
                min = links_list.len();
            } else {
                // equal
                nodes_to_remove.push(node);
            }
        }
        // actually remove them
        for node_to_remove in nodes_to_remove {
            self.remove_node(node_to_remove);
        }
    }

    fn shrink_to_single(&mut self) -> u32 {
        while self.links.len() > 1 {
            self.shrink();
        }
        *self.links.keys().next().unwrap()
    }

    fn parse(input: &str) -> Lights {
        let mut lights = Lights::default();
        for line in input.lines() {
            let (node, neighbors) = line.split_once('-').unwrap();
            let node = node.parse().unwrap();
            for neighbor in neighbors.split(',') {
                lights.add_link(node, neighbor.parse().unwrap());
            }
        }
        lights
    }
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let mut lights = Lights::parse(input);
    u64::from(lights.shrink_to_single()) // 1347 correct
}

fn part2(input: &str) -> u64 {
    todo!("part 2")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the puzzle text here.
    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
