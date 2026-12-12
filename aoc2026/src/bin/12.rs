use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use aoc_utils::*;
use itertools::Itertools;

advent_of_code::solution!(12);

use Dir::*;

type Grid = Vec<Vec<char>>;
type DirPair = (Dir, Dir);

// ordered Dir pairs (could have used UPair but *shrug*)
const DIR_PAIRS: [DirPair; 6] = [
    (Up, Down),
    (Up, Left),
    (Up, Right),
    (Down, Left),
    (Down, Right),
    (Left, Right),
];

fn dir_pair_idx(pair: DirPair) -> usize {
    let mut pair = pair;
    // order first
    if pair.0 > pair.1 {
        pair = (pair.1, pair.0);
    }
    match pair {
        (Up, Down) => 0,
        (Up, Left) => 1,
        (Up, Right) => 2,
        (Down, Left) => 3,
        (Down, Right) => 4,
        (Left, Right) => 5,
        _ => panic!("Impossible upair in upair_to_idx"),
    }
}

fn dir_to_start_pos(dir: &Dir, bounds: Bounds) -> Point {
    match dir {
        Up => Point(0, bounds.1 / 2),
        Down => Point(bounds.0, bounds.1 / 2),
        Left => Point(bounds.0 / 2, 0),
        Right => Point(bounds.0 / 2, bounds.1),
    }
}

fn bfs(pair: DirPair, grid: &Grid) -> u64 {
    let mut seen = HashSet::new();
    let b = grid.bounds();
    let start_dir = pair.0;
    let start = dir_to_start_pos(&start_dir, b);
    let end = dir_to_start_pos(&pair.1, b);
    let mut queue = VecDeque::new();
    queue.push_back((0u64, start, start_dir.rev()));
    seen.insert((start, start_dir.rev()));
    while let Some((l, p, d)) = queue.pop_front() {
        if p == end {
            return l;
        }
        for d2 in Dir::ALL {
            let p2 = d2.next(p, b);
            if d2 == d.rev() || p2.is_none_or(|p2| grid[p2] == '#' || seen.contains(&(p2, d2))) {
                continue;
            }
            let p2 = p2.unwrap();
            queue.push_back((l + 1, p2, d2));
            seen.insert((p2, d2));
        }
    }
    u64::MAX
}

fn dijkstra(pair: DirPair, grid: &Grid, costs: &HashMap<char, [u64; 6]>) -> u64 {
    let mut seen = HashSet::new();
    let b = grid.bounds();
    let start_dir = pair.0;
    let start = dir_to_start_pos(&start_dir, b);
    let end_dir = pair.1;
    let end = dir_to_start_pos(&end_dir, b);
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, start, start_dir.rev())));
    let mut best = u64::MAX;
    while let Some(Reverse((l, p, d))) = heap.pop() {
        if l >= best {
            break;
        }
        for d2 in Dir::ALL {
            if d2 == d.rev() {
                continue;
            }
            let cost = costs[&grid[p]][dir_pair_idx((d.rev(), d2))];
            if cost == u64::MAX {
                continue;
            }
            // we are exiting out the end
            if p == end && d2 == end_dir {
                best = best.min(l + cost);
                continue;
            }
            if let Some(p2) = d2.next(p, b)
                && seen.insert((p2, d2))
            {
                // +1 for leaving the node
                heap.push(Reverse((l + cost + 1, p2, d2)));
            }
        }
    }
    best
}

// 8 recursive expansions
// First, find cost of moving between the 4 edges for each mundane map
// Then, for each layer, find of the cost between the 4 edges of each "complex" map
// One assumption reduces complexity a lot:  Let's assume you always enter and exit the middle of
// grids, even after a recursive expansion.
pub fn part_one(input: &str) -> Option<u64> {
    let rooms: HashMap<char, (Grid, Grid)> = input
        .blocks()
        .chunks(3)
        .into_iter()
        .map(|mut bs| {
            let name = bs.next().unwrap().trim().chars().nth(6).unwrap();
            let template = bs.next().unwrap().c_map();
            let mundane = bs.next().unwrap().c_map();
            (name, (template, mundane))
        })
        .collect();
    let mundane_costs: HashMap<char, [u64; 6]> = rooms
        .iter()
        .map(|(&k, v)| {
            let mut costs = [u64::MAX; 6];
            for (i, pair) in DIR_PAIRS.iter().enumerate() {
                costs[i] = bfs(*pair, &v.1);
            }
            (k, costs)
        })
        .collect();
    let mut curr_costs = mundane_costs;
    for _ in 1..9 {
        curr_costs = rooms
            .iter()
            .map(|(&k, v)| {
                let mut costs = [u64::MAX; 6];
                for (i, pair) in DIR_PAIRS.iter().enumerate() {
                    costs[i] = dijkstra(*pair, &v.0, &curr_costs);
                }
                (k, costs)
            })
            .collect()
    }
    Some(dijkstra((Left, Right), &rooms[&'T'].0, &curr_costs))
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
