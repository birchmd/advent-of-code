use {
    aoc_core::{matrix::IntegerMatrix, Solution},
    std::collections::{HashMap, HashSet},
};

const SHOVEL: &str = "SHOVEL";

pub struct Day7;

impl<'a> Solution<'a> for Day7 {
    type Input = HashMap<&'a str, Vec<Instruction<'a>>>;
    type Output1 = (i64, i64);
    type Output2 = (i64, i64);

    fn parse_input(data: &'a str) -> Self::Input {
        let mut result: Self::Input = HashMap::new();
        for l in data.lines() {
            let (name, instruction) = Instruction::parse(l);
            result.entry(name).or_default().push(instruction);
        }
        result
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        // For part 1 there is only one instruction for the relevant entries
        let simplified = input
            .into_iter()
            .filter_map(|(name, instructions)| {
                if instructions.len() == 1 {
                    Some((name, instructions[0]))
                } else {
                    None
                }
            })
            .collect();
        resolve(SHOVEL, simplified)
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        // For this part we need to solve for X, but it depends on
        // variables that are not explicitly named as an instruction.
        // We need to set up a matrix of dependencies and then solve it
        // for the necessary variable.
        //
        // First we get a complete list of all the named variables.
        let mut all_variables: HashSet<&str> = HashSet::new();
        for (name, instructions) in &input {
            all_variables.insert(*name);
            for instruction in instructions {
                match instruction {
                    Instruction::At { .. } => (),
                    Instruction::Displaced { from, .. } => {
                        all_variables.insert(*from);
                    }
                    Instruction::Between(a, b) => {
                        all_variables.insert(*a);
                        all_variables.insert(*b);
                    }
                }
            }
        }
        // Then sort it so that each one has a unique index
        let index_lookup: HashMap<&str, usize> = {
            let mut tmp: Vec<&str> = all_variables.into_iter().collect();
            tmp.sort_unstable();
            let mut index_lookup = HashMap::new();
            for (i, name) in tmp.into_iter().enumerate() {
                index_lookup.insert(name, i);
            }
            index_lookup
        };
        // Now we have to set up the matrix. It is an augmented matrix representing
        // the equations given in the input. It has `2n + 1` columns because each equation
        // can relate up to `2n` variables (we treat x and y coordinates separately) and there
        // is one constant on the other side of the equation.
        let n = index_lookup.len();
        let augment_index = 2 * n;
        let mut matrix = IntegerMatrix { rows: Vec::new() };
        for (name, instructions) in input {
            let i = index_lookup[name];
            for instruction in instructions {
                let mut x_row = vec![0; augment_index + 1];
                let mut y_row = vec![0; augment_index + 1];
                x_row[i] = 1;
                y_row[i + n] = 1;
                match instruction {
                    Instruction::At { x, y } => {
                        x_row[augment_index] = x;
                        y_row[augment_index] = y;
                    }
                    Instruction::Displaced { dx, dy, from } => {
                        let j = index_lookup[from];
                        x_row[j] = -1;
                        x_row[augment_index] = dx;
                        y_row[j + n] = -1;
                        y_row[augment_index] = dy;
                    }
                    Instruction::Between(a, b) => {
                        x_row[i] = 2;
                        y_row[i + n] = 2;
                        let j = index_lookup[a];
                        x_row[j] = -1;
                        y_row[j + n] = -1;
                        let j = index_lookup[b];
                        x_row[j] = -1;
                        y_row[j + n] = -1;
                    }
                }
                matrix.rows.push(x_row);
                matrix.rows.push(y_row);
            }
        }
        // Row-reduce the matrix to solve it.
        matrix.partial_row_reduce();
        // Find the rows where the `X` indices are
        let i = index_lookup["X"];
        let x_row = matrix.rows.iter().find(|row| row[i] != 0).unwrap();
        let y_row = matrix.rows.iter().find(|row| row[i + n] != 0).unwrap();
        let x = x_row[augment_index] / x_row[i];
        let y = y_row[augment_index] / y_row[i + n];
        (x, y)
    }
}

fn resolve<'a>(goal: &'a str, mut input: HashMap<&'a str, Instruction<'a>>) -> (i64, i64) {
    let mut stack = Vec::new();
    stack.push(goal);
    while let Some(name) = stack.last().copied() {
        match input[name] {
            Instruction::At { .. } => {
                stack.pop();
            }
            Instruction::Displaced { dx, dy, from } => {
                if let Some((new_x, new_y)) =
                    resolve_or_push(from, &input, |x, y| (x + dx, y + dy), &mut stack)
                {
                    input.insert(name, Instruction::At { x: new_x, y: new_y });
                    stack.pop();
                }
            }
            Instruction::Between(a, b) => {
                let maybe_a = resolve_or_push(a, &input, id, &mut stack);
                let maybe_b = resolve_or_push(b, &input, id, &mut stack);
                if let (Some((x1, y1)), Some((x2, y2))) = (maybe_a, maybe_b) {
                    let new_x = (x1 + x2) / 2;
                    let new_y = (y1 + y2) / 2;
                    input.insert(name, Instruction::At { x: new_x, y: new_y });
                    stack.pop();
                }
            }
        }
    }
    match input[goal] {
        Instruction::At { x, y } => (x, y),
        _ => panic!("Failed to resolve position"),
    }
}

fn resolve_or_push<'a, F>(
    name: &'a str,
    instructions: &HashMap<&'a str, Instruction<'a>>,
    resolver: F,
    stack: &mut Vec<&'a str>,
) -> Option<(i64, i64)>
where
    F: FnOnce(i64, i64) -> (i64, i64),
{
    if let Instruction::At { x, y } = instructions
        .get(name)
        .unwrap_or_else(|| panic!("Failed to find {name}"))
    {
        return Some(resolver(*x, *y));
    }
    stack.push(name);
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction<'a> {
    At { x: i64, y: i64 },
    Displaced { dx: i64, dy: i64, from: &'a str },
    Between(&'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn parse(input: &'a str) -> (&'a str, Self) {
        let (name, remainder) = input.trim().split_once(" is ").unwrap();
        if remainder.starts_with("at ") {
            let (x, y) = parse_pair(remainder.trim_prefix("at "));
            return (name, Self::At { x, y });
        }
        if remainder.starts_with("between ") {
            let (a, b) = remainder
                .trim_prefix("between ")
                .split_once(" and ")
                .unwrap();
            return (name, Self::Between(a, b));
        }
        let (pair, from) = remainder.split_once(" from ").unwrap();
        let (dx, dy) = parse_pair(pair);
        (name, Self::Displaced { dx, dy, from })
    }
}

fn parse_pair(input: &str) -> (i64, i64) {
    let (x, y) = input.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn id(x: i64, y: i64) -> (i64, i64) {
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day7_example.txt");

    #[test]
    fn test_part1() {
        let input = Day7::parse_input(EXAMPLE_INPUT);
        let output = Day7::part_1(input);
        assert_eq!(output, (10185, 13797));
    }
}
