use std::collections::{HashSet, VecDeque};

use aoc_utils::*;
use itertools::Itertools;

use Dir::*;

advent_of_code::solution!(10);

fn bfs(grid: &Vec<Vec<char>>, start: Point) -> u64 {
    let b = Bounds(grid.len(), grid[0].len());
    let mut seen = vec![vec![false; grid[0].len()]; grid.len()];
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    seen[start] = true;
    while let Some((p, l)) = queue.pop_front() {
        if grid[p] == 'S' {
            return l;
        }
        Dir::neighbors(p, b).into_iter().for_each(|p2| {
            if grid[p2] != '#' && !seen[p2] {
                queue.push_back((p2, l + 1));
                seen[p2] = true;
            }
        });
    }
    0
}

pub fn part_one(input: &str) -> Option<u64> {
    let sections = input.mblocks(|s| s.c_map());
    Some(
        sections
            .into_iter()
            .map(|g| {
                let starts = g.points_iter().filter(|c| g[*c] == '@');
                starts.into_iter().map(|p| bfs(&g, p)).sum::<u64>()
            })
            .product(),
    )
}

fn hash_points(ps: &[Point], b: Bounds) -> u128 {
    let cells = (b.0 * b.1) as u128;
    ps.iter()
        .fold(0u128, |acc, p| acc * cells + (p.0 * b.1 + p.1) as u128)
}

fn hash_point_dir(p: Point, b: Bounds, d: Dir) -> usize {
    p.0 * b.1 + p.1 + (b.0 * b.1 * d as usize)
}

fn multi_search(grid: &Vec<Vec<char>>) -> u64 {
    let b = Bounds(grid.len(), grid[0].len());
    let mut precomputed_next = vec![Point(0, 0); b.0 * b.1 * 4];
    grid.points_iter().for_each(|p| {
        if grid[p] == '#' {
            // don't care, robots can't be here
            return;
        }
        [Up, Down, Left, Right].into_iter().for_each(|d| {
            let idx = hash_point_dir(p, b, d);
            let next_p = d.next(p, b).expect("Map has border");
            if grid[next_p] != '#' {
                precomputed_next[idx] = next_p;
            } else {
                precomputed_next[idx] = p;
            }
        });
    });
    // the example and input both have robots sectioned into rects by column
    // therefore, we know robot start and end order are the same
    let victory_state = grid.points_iter().filter(|c| grid[*c] == 'S').collect_vec();
    let mut seen_states: HashSet<u128> = HashSet::new();
    let mut queue = VecDeque::new();
    let starts = grid.points_iter().filter(|c| grid[*c] == '@').collect_vec();
    let start_hash = hash_points(&starts, b);
    seen_states.insert(start_hash);
    queue.push_back((starts, 0));
    while let Some((ps, l)) = queue.pop_front() {
        for d in [Up, Down, Left, Right] {
            let new_ps = ps
                .iter()
                .map(|p| precomputed_next[hash_point_dir(*p, b, d)])
                .collect_vec();
            if new_ps == victory_state {
                return l + 1;
            }
            let hash = hash_points(&new_ps, b);
            if seen_states.insert(hash) {
                queue.push_back((new_ps, l + 1));
            }
        }
    }
    0
}

pub fn part_two(input: &str) -> Option<u64> {
    let sections = input.mblocks(|s| s.c_map());
    Some(sections.into_iter().map(|g| multi_search(&g)).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
