use std::{collections::HashMap, sync::LazyLock};

use aoc_utils::*;
use regex::Regex;
use z3::{SatResult, Solver, ast::Int};

advent_of_code::solution!(7);

#[derive(Debug, PartialEq)]
enum Instruction {
    Loc { id: usize, pos: IPoint },
    Offset { id: usize, by: IPoint, from: usize },
    Between { id: usize, from: [usize; 2] },
}

impl Instruction {
    fn id(&self) -> usize {
        match self {
            Instruction::Loc { id, pos: _ } => *id,
            Instruction::Offset { id, by: _, from: _ } => *id,
            Instruction::Between { id, from: _ } => *id,
        }
    }

    fn from_str<'a>(input: &'a str, mapper: &mut UniqueStrIdMapper<'a>) -> Self {
        if input.contains(" at ") {
            let parts = LOC_RE.captures(input).expect("Loc regex should match");
            let id = mapper.id(parts.get(1).unwrap().as_str());
            let pos = IPoint(parts.get_num(2), parts.get_num(3));
            Instruction::Loc { id, pos }
        } else if input.contains(" from ") {
            let parts = OFFSET_RE.captures(input).expect("Loc regex should match");
            let id = mapper.id(parts.get(1).unwrap().as_str());
            let by = IPoint(parts.get_num(2), parts.get_num(3));
            let from = mapper.id(parts.get(4).unwrap().as_str());
            Instruction::Offset { id, by, from }
        } else if input.contains(" between ") {
            let parts = BETWEEN_RE.captures(input).expect("Loc regex should match");
            let id = mapper.id(parts.get(1).unwrap().as_str());
            let from_1 = mapper.id(parts.get(2).unwrap().as_str());
            let from_2 = mapper.id(parts.get(3).unwrap().as_str());
            Instruction::Between {
                id,
                from: [from_1, from_2],
            }
        } else {
            panic!("Unknown instruction found")
        }
    }
}

static LOC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is at (-?\d+),(-?\d+)$").unwrap());
static OFFSET_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap());
static BETWEEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap());

// decode instructions
// build a graph of related nodes from SHOVEL root until "is at" leafs
// solve the graph recursively
pub fn part_one(input: &str) -> Option<String> {
    let mut mapper = UniqueStrIdMapper::new();
    let mut final_pos = HashMap::<usize, IPoint>::new();
    let instructions: HashMap<usize, Instruction> = input
        .lines()
        .map(|l| Instruction::from_str(l, &mut mapper))
        .inspect(|i| {
            if let Instruction::Loc { id, pos } = i {
                final_pos.insert(*id, *pos);
            }
        })
        .map(|i| (i.id(), i))
        .collect();
    let shovel = mapper.id("SHOVEL");
    let mut stack = Vec::new();
    stack.push(shovel);
    while let Some(curr) = stack.pop() {
        if !final_pos.contains_key(&curr) {
            stack.push(curr);
            let i = instructions.get(&curr).unwrap();
            match i {
                Instruction::Loc { id: _, pos: _ } => panic!("Should avoid hitting here"),
                Instruction::Offset { id: _, by, from } => {
                    if let Some(from_pos) = final_pos.get(from) {
                        final_pos.insert(curr, *from_pos + *by);
                    } else {
                        stack.push(*from);
                    }
                }
                Instruction::Between { id: _, from } => {
                    if let Some(from1) = final_pos.get(&from[0]) {
                        if let Some(from2) = final_pos.get(&from[1]) {
                            let fromsum = *from1 + *from2;
                            let new_pos = IPoint(fromsum.0 / 2, fromsum.1 / 2);
                            final_pos.insert(curr, new_pos);
                        } else {
                            stack.push(from[1]);
                        }
                    } else {
                        if !final_pos.contains_key(&from[1]) {
                            stack.push(from[1]);
                        }
                        stack.push(from[0]);
                    }
                }
            }
        }
    }
    let IPoint(x, y) = final_pos.get(&shovel).expect("Should have found shovel");
    Some(format!("{x},{y}"))
}

// find position of X, which does not have it's own "X is " instruction.
// X is a "from" item.  Need to convert each instruction to a linear equation
// and use a sat solver *sigh*
pub fn part_two(input: &str) -> Option<String> {
    let mut mapper = UniqueStrIdMapper::new();
    // after solving part_one, while looking for X I noticed there can
    // actually be multiple instructions per id, so using a HashMap was
    // not techincally valid, but gave a valid answer *shrug*.
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|l| Instruction::from_str(l, &mut mapper))
        .collect();
    let x_id = mapper.id("X");

    let solver = Solver::new();
    // one pair of (x, y) variables per id
    let vars: Vec<(Int, Int)> = (0..mapper.count())
        .map(|i| {
            (
                Int::new_const(format!("{i}_x")),
                Int::new_const(format!("{i}_y")),
            )
        })
        .collect();
    let two = Int::from_i64(2);

    for instruction in &instructions {
        match instruction {
            Instruction::Loc { id, pos } => {
                solver.assert(vars[*id].0.eq(Int::from_i64(pos.0)));
                solver.assert(vars[*id].1.eq(Int::from_i64(pos.1)));
            }
            Instruction::Offset { id, by, from } => {
                solver.assert(vars[*id].0.eq(&vars[*from].0 + Int::from_i64(by.0)));
                solver.assert(vars[*id].1.eq(&vars[*from].1 + Int::from_i64(by.1)));
            }
            Instruction::Between { id, from } => {
                // 2 * mid == a + b
                solver.assert((&two * &vars[*id].0).eq(&vars[from[0]].0 + &vars[from[1]].0));
                solver.assert((&two * &vars[*id].1).eq(&vars[from[0]].1 + &vars[from[1]].1));
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model().unwrap();
    let x = model.eval(&vars[x_id].0, true).unwrap().as_i64().unwrap();
    let y = model.eval(&vars[x_id].1, true).unwrap().as_i64().unwrap();
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(String::from("10185,13797")));
    }

    #[test]
    fn test_part_two() {
        // noop - X does not exist in example data
    }
}
