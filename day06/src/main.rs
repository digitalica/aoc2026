use std::fs;

use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, Default)]
struct Lights {
    links: HashMap<u32, HashSet<u32>>,
    distances: HashMap<(u32, u32), u32>,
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
        // clear distances
        self.distances.clear();
    }

    fn add_link(&mut self, n1: u32, n2: u32) {
        // add link and reverse
        self.links.entry(n1).or_default().insert(n2);
        self.links.entry(n2).or_default().insert(n1);
        // clear distances
        self.distances.clear();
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
        // clear distances
        self.distances.clear();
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

    fn nodes(&self) -> impl Iterator<Item = u32> {
        self.links.keys().copied()
    }

    fn neighbors(&self, id: u32) -> Vec<u32> {
        self.links.get(&id).unwrap().iter().copied().collect()
    }

    fn distance(&mut self, n1: u32, n2: u32) -> u32 {
        if &self.distances.len() < &self.links.len() {
            self.calculate_distances();
        }
        if (n1 > n2) {
            *self.distances.get(&(n2, n1)).unwrap()
        } else {
            *self.distances.get(&(n1, n2)).unwrap()
        }
    }

    fn calculate_distances(&mut self) {
        if self.distances.len() > 0 {
            panic!("er zijn al distances")
        }
        let mut nodelist: Vec<u32> = self.links.keys().cloned().collect();
        nodelist.sort();
        let mut max = 1;
        loop {
            let mut something_changed = false;
            for p1 in 0..nodelist.len() - 1 {
                for p2 in p1 + 1..nodelist.len() {
                    let n1 = nodelist[p1];
                    let n2 = nodelist[p2];
                    // if distance already known: stop
                    if self.distances.contains_key(&(n1, n2)) {
                        continue;
                    }
                    // if max is 1 , just add distance 1 for neighbors
                    if max == 1 && self.neighbors(n1).contains(&n2) {
                        self.distances.insert((n1, n2), 1);
                        something_changed = true;
                        continue;
                    } else if max > 1 {
                        // add distance if there is a neighbor
                        for n in self.neighbors(n1) {
                            let mut na: u32 = n;
                            let mut nb: u32 = n2;
                            if na > nb {
                                // make sure na is smallest
                                (na, nb) = (nb, na);
                            }
                            if na != nb
                                && self.distances.contains_key(&(na, nb))
                                && max - 1 == *self.distances.get(&(na, nb)).unwrap()
                            {
                                // neighbor found max-1 away, so we are max away.
                                self.distances.insert((n1, n2), max);
                                something_changed = true;
                                continue;
                            }
                        }
                    }
                }
            }
            if !something_changed {
                break;
            }
            max += 1;
        }
        dbg!(&self.distances);
    }
}

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!(
        "Part 2: {:?}",
        part2(&input, 2026, 1, 47, 30, 2, 29, 59, 3, 56, 35)
    ); // 33, 41
}

fn part1(input: &str) -> u64 {
    let mut lights = Lights::parse(input);
    u64::from(lights.shrink_to_single()) // 1347 correct
}

fn part2(
    input: &str,
    id: u32,
    id1: u32,
    x1: u32,
    y1: u32,
    id2: u32,
    x2: u32,
    y2: u32,
    id3: u32,
    x3: u32,
    y3: u32,
) -> (u32, u32) {
    let mut lights = Lights::parse(input);
    let mut positions: HashMap<u32, (u32, u32)> = HashMap::new();
    positions.insert(id1, (x1, y1));
    positions.insert(id2, (x2, y2));
    positions.insert(id3, (x3, y3));
    dbg!(&positions);

    loop {
        let mut something_changed = false;
        let nodes: Vec<u32> = lights.nodes().collect();
        for n in nodes {
            // als we deze pos al hebben, prima.
            if positions.contains_key(&n) {
                continue;
            }
            let mut candidates: HashSet<(u32, u32)> = HashSet::new();
            for neighbor in lights.neighbors(n) {
                if !positions.contains_key(&neighbor) {
                    continue;
                }
                // n has no position yet, but a neighbor with a position
                // so we can put this up, down left or right from that neighbor
                for offset in [(1, 2), (2, 1), (1, 0), (0, 1)] {
                    let opt_x = positions.get(&neighbor).unwrap().0 + offset.0 - 1;
                    let opt_y = positions.get(&neighbor).unwrap().1 + offset.1 - 1;
                    let mut looksgood = true;
                    for (&n2, pos) in &positions {
                        if opt_x == pos.0 && opt_y == pos.1 {
                            looksgood = false;
                            break;
                        }
                        let tc_distance = opt_x.abs_diff(pos.0) + opt_y.abs_diff(pos.1);
                        if tc_distance != lights.distance(n, n2) {
                            looksgood = false;
                            break;
                        }
                    }
                    if looksgood {
                        candidates.insert((opt_x, opt_y));
                    }
                }
            }
            if candidates.len() == 1 {
                positions.insert(n, candidates.into_iter().next().unwrap());
                something_changed = true;
            }
        }
        if !something_changed {
            break;
        }
        dbg!(&positions);
    }
    *positions.get(&id).expect("missing value")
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
    fn part1_distance() {
        let mut lights = Lights::parse(EXAMPLE);
        assert_eq!(lights.distance(4, 1), 1);
        assert_eq!(lights.distance(1, 4), 1);
        assert_eq!(lights.distance(4, 2), 2);
        assert_eq!(lights.distance(4, 5), 3);
        assert_eq!(lights.distance(4, 7), 4);

        assert_eq!(lights.distance(6, 1), 1);
        assert_eq!(lights.distance(6, 2), 2);
        assert_eq!(lights.distance(6, 3), 2);
        assert_eq!(lights.distance(6, 4), 2);
        assert_eq!(lights.distance(6, 5), 1);
        assert_eq!(lights.distance(6, 7), 2);
        assert_eq!(lights.distance(6, 8), 1);
        assert_eq!(lights.distance(6, 9), 1);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE, 7, 1, 11, 20, 2, 10, 22, 3, 12, 20), (12, 22));
    }
}
