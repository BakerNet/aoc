use std::collections::{HashMap, HashSet};

use aoc_utils::*;
use itertools::Itertools;

advent_of_code::solution!(6);

#[derive(Clone, Copy, Debug, Default)]
struct Node {
    id: u32,
    edges: [u32; 4],
}

impl Node {
    fn add_edge(&mut self, to: u32) {
        for item in self.edges.iter_mut() {
            if *item == 0 {
                *item = to;
                return;
            }
        }
        panic!("No available edge slots");
    }

    fn remove_edge(&mut self, to_remove: u32) {
        for item in self.edges.iter_mut() {
            if *item == to_remove {
                *item = 0;
                return;
            }
        }
    }

    fn num_edges(&self) -> usize {
        let mut n = 0;
        for e in self.edges.iter() {
            if *e != 0 {
                n += 1;
            }
        }
        n
    }

    fn neighbors(&self) -> impl Iterator<Item = u32> {
        self.edges.into_iter().filter(|x| *x != 0)
    }
}

fn node_map(input: &str) -> HashMap<u32, Node> {
    let mut nodes = HashMap::new();
    input.lines().for_each(|l| {
        let mut parts = l.split("-");
        let from = parts
            .next()
            .expect("Should be first id")
            .parse::<u32>()
            .expect("Should be int");
        nodes.entry(from).or_insert(Node {
            id: from,
            edges: [0; 4],
        });
        parts
            .next()
            .expect("Should be list")
            .split(",")
            .map(|to| to.parse::<u32>().expect("Should be int"))
            .for_each(|to| {
                let to_node = nodes.entry(to).or_insert(Node {
                    id: to,
                    edges: [0; 4],
                });
                to_node.add_edge(from);
                let from_node = nodes.get_mut(&from).unwrap();
                from_node.add_edge(to);
            });
    });
    nodes
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut nodes = node_map(input);
    while nodes.len() > 1 {
        let to_peel = nodes
            .values()
            .filter_map(|n| if n.num_edges() < 4 { Some(*n) } else { None })
            .collect_vec();
        for n in to_peel {
            nodes.remove(&n.id);
            for other in n.edges {
                if other > 0 {
                    nodes.entry(other).and_modify(|n2| n2.remove_edge(n.id));
                }
            }
        }
    }
    assert!(nodes.len() == 1);
    let center = nodes.keys().next().unwrap();
    Some(*center as u64)
}

fn build_grid(nodes: HashMap<u32, Node>) -> Vec<Vec<u32>> {
    let start = *nodes
        .iter()
        .find(|(_, n)| n.num_edges() == 2)
        .expect("Should find a corner")
        .0;
    let mut seen = HashSet::from([start]);
    let mut first_row = vec![start];
    let mut curr_col = 0;
    // build first row
    loop {
        let n = &nodes[&first_row[curr_col]];
        if curr_col > 0 && n.num_edges() == 2 {
            break;
        }
        let next = n
            .neighbors()
            .find(|x| !seen.contains(x) && nodes[x].num_edges() < 4)
            .expect("Should find next border node");
        curr_col += 1;
        first_row.push(next);
        seen.insert(next);
    }
    let mut grid = vec![first_row];
    loop {
        let next_row = grid
            .last()
            .unwrap()
            .iter()
            .filter_map(|i| nodes[i].neighbors().find(|x| !seen.contains(x)))
            .collect_vec();
        if next_row.is_empty() {
            break;
        }
        seen.extend(&next_row);
        grid.push(next_row);
    }
    grid
}

pub fn part_two(input: &str) -> Option<String> {
    let (target, anchors) = if cfg!(test) {
        (7, [IPoint(11, 20), IPoint(10, 22), IPoint(12, 20)])
    } else {
        (2026, [IPoint(47, 30), IPoint(29, 59), IPoint(56, 35)])
    };
    let nodes = node_map(input);
    let grid = build_grid(nodes);
    let ids = [1, 2, 3, target];
    let mut pos = [IPoint(0, 0); 4];
    for (row, v) in grid.iter().enumerate() {
        for (col, i) in v.iter().enumerate() {
            if let Some(k) = ids.iter().position(|x| x == i) {
                pos[k] = IPoint(row as i64, col as i64);
            }
        }
    }
    // try all 8 possible orientations
    for transpose in [false, true] {
        for rev_row in [1, -1] {
            for rev_col in [1, -1] {
                let orient = |p: IPoint| {
                    let mut new_p = if transpose { IPoint(p.1, p.0) } else { p };
                    new_p.0 *= rev_row;
                    new_p.1 *= rev_col;
                    new_p
                };
                let p1 = orient(pos[0]);
                let shift = IPoint(anchors[0].0 - p1.0, anchors[0].1 - p1.1);

                if orient(pos[1]) + shift == anchors[1] && orient(pos[2]) + shift == anchors[2] {
                    // we found the correct orientation
                    let IPoint(x, y) = orient(pos[3]) + shift;
                    return Some(format!("{x},{y}"));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("12,22")));
    }
}
