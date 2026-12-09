use std::collections::{HashSet, VecDeque};

use aoc_utils::*;

advent_of_code::solution!(9);

use Dir::*;
use Trace::*;

#[derive(Debug, Copy, Clone, PartialEq)]
enum Trace {
    Obstruction,
    Damaged,
    UpDown,
    LeftRight,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '#' => Obstruction,
            '.' => Damaged,
            '|' => UpDown,
            '-' => LeftRight,
            'F' => DownRight,
            '7' => DownLeft,
            'L' => UpRight,
            'J' => UpLeft,
            _ => panic!("Unexpected input"),
        }
    }
}

// Each pipe and the two sides it opens to.
const PIPES: [(Trace, Dir, Dir); 6] = [
    (UpDown, Up, Down),
    (LeftRight, Left, Right),
    (DownRight, Down, Right),
    (DownLeft, Down, Left),
    (UpRight, Up, Right),
    (UpLeft, Up, Left),
];

impl Trace {
    fn cost(self, pos: Point) -> usize {
        let base = match self {
            Obstruction | Damaged => 0,
            UpDown => 2,
            LeftRight => 3,
            DownRight => 5,
            DownLeft => 7,
            UpRight => 11,
            UpLeft => 13,
        };
        base * (1 + pos.0 + 1000 * pos.1)
    }

    fn out_dirs(self) -> Option<(Dir, Dir)> {
        PIPES.iter().find(|p| p.0 == self).map(|&(_, a, b)| (a, b))
    }

    fn opens_to(self, d: Dir) -> bool {
        self == Damaged || self.out_dirs().is_some_and(|(a, b)| a == d || b == d)
    }

    fn sides(grid: &[Vec<Trace>], pos: Point, bounds: Bounds) -> [Option<Trace>; 4] {
        [Up, Down, Left, Right].map(|d| d.next(pos, bounds).map(|n| grid[n.0][n.1]))
    }

    fn candidates(grid: &[Vec<Trace>], pos: Point, bounds: Bounds) -> Vec<Self> {
        let sides = Self::sides(grid, pos, bounds);
        PIPES
            .iter()
            .filter(|&&(_, a, b)| {
                sides[a as usize].is_some_and(|t| t.opens_to(a.rev()))
                    && sides[b as usize].is_some_and(|t| t.opens_to(b.rev()))
                    // no other dir can have a side open to this
                    && ![Up, Down, Left, Right]
                        .into_iter()
                        .filter(|&d| d != a && d != b)
                        .any(|d| {
                            sides[d as usize].is_some_and(|t| t != Damaged && t.opens_to(d.rev()))
                        })
            })
            .map(|&(t, ..)| t)
            .collect()
    }
}

fn all_damaged(grid: &Vec<Vec<Trace>>) -> VecDeque<Point> {
    grid.points_iter().filter(|p| grid[*p] == Damaged).collect()
}

fn damaged_neighbors(grid: &[Vec<Trace>], p: Point, bounds: Bounds) -> VecDeque<Point> {
    Dir::neighbors(p, bounds)
        .into_iter()
        .filter(|np| grid[np.0][np.1] == Damaged)
        .collect()
}

fn deduce_grid(grid: &mut Vec<Vec<Trace>>, mut queue: VecDeque<Point>) -> bool {
    let bounds = Bounds(grid.len() - 1, grid[0].len() - 1);
    let mut queued: HashSet<Point> = queue.iter().copied().collect();
    while let Some(p) = queue.pop_front() {
        queued.remove(&p);
        let cands = Trace::candidates(grid, p, bounds);
        if cands.is_empty() {
            return false;
        }
        if cands.len() == 1 {
            let t = cands[0];
            grid[p] = t;
            for np in damaged_neighbors(grid, p, bounds) {
                if queued.insert(np) {
                    queue.push_back(np);
                }
            }
        }
    }
    true
}

/// Follow the trace from `start`, leaving through its first side.
/// Returns the length of the loop if the trace closes back on `start`.
fn loop_len(
    grid: &[Vec<Trace>],
    bounds: Bounds,
    start: Point,
    seen: &mut [Vec<bool>],
) -> Option<usize> {
    let (mut pos, mut d) = (start, grid[start.0][start.1].out_dirs()?.0);
    let mut len = 0;
    loop {
        seen[pos.0][pos.1] = true;
        len += 1;
        let n = d.next(pos, bounds)?;
        if n == start {
            return Some(len);
        }
        if seen[n.0][n.1] {
            return None;
        }
        let (a, b) = grid[n.0][n.1].out_dirs()?; // damaged/obstruction: the trace is still open
        d = if a == d.rev() { b } else { a };
        pos = n;
    }
}

/// True if some closed loop exists that doesn't cover all `total` traces.
fn has_partial_loop(grid: &Vec<Vec<Trace>>, bounds: Bounds, total: usize) -> bool {
    let mut seen = vec![vec![false; grid[0].len()]; grid.len()];
    grid.points_iter().any(|p| {
        !seen[p.0][p.1] && loop_len(grid, bounds, p, &mut seen).is_some_and(|len| len != total)
    })
}

fn solve(
    mut grid: Vec<Vec<Trace>>,
    queue: VecDeque<Point>,
    bounds: Bounds,
    total: usize,
) -> Option<Vec<Vec<Trace>>> {
    if !deduce_grid(&mut grid, queue) || has_partial_loop(&grid, bounds, total) {
        return None;
    }
    // Branch on the most constrained damaged trace (2 options is the minimum after
    // propagation, so stop looking once we see one); none left means we're done.
    let mut best: Option<(Point, Vec<Trace>)> = None;
    for p in grid.points_iter().filter(|p| grid[*p] == Damaged) {
        let cands = Trace::candidates(&grid, p, bounds);
        let done = cands.len() <= 2;
        if best.as_ref().is_none_or(|(_, b)| cands.len() < b.len()) {
            best = Some((p, cands));
        }
        if done {
            break;
        }
    }
    let Some((p, cands)) = best else {
        return Some(grid);
    };
    cands.into_iter().find_map(|t| {
        let mut next = grid.clone();
        next[p] = t;
        let queue = damaged_neighbors(&next, p, bounds);
        solve(next, queue, bounds, total)
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = input.c_mmap(Trace::from);
    let queue = all_damaged(&grid);
    deduce_grid(&mut grid, queue);
    Some(grid.points_iter().map(|p| grid[p].cost(p)).sum::<usize>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = input.c_mmap(Trace::from);
    let bounds = Bounds(grid.len() - 1, grid[0].len() - 1);
    let total = grid
        .points_iter()
        .filter(|p| grid[*p] != Obstruction)
        .count();
    let queue = all_damaged(&grid);
    let grid = solve(grid, queue, bounds, total).expect("Should have found solution");
    Some(grid.points_iter().map(|p| grid[p].cost(p)).sum::<usize>() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
        let result2 = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result2, Some(1853455))
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2663193));
    }
}
