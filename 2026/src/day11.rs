use {aoc_core::Solution, std::collections::BTreeMap};

type Check = fn(Range, i64) -> Option<Range>;

pub struct Day11;

impl Solution<'_> for Day11 {
    type Input = Vec<Instruction>;
    type Output1 = i64;
    type Output2 = usize;

    fn parse_input(data: &'_ str) -> Self::Input {
        data.lines().map(Instruction::from_str).collect()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        let mut acc = 2026;
        for instruction in input {
            let new_value = match instruction.condition {
                None => update_value(acc, instruction.update),
                Some(Condition::Gt(y)) if acc > y => update_value(acc, instruction.update),
                Some(Condition::Lt(y)) if acc < y => update_value(acc, instruction.update),
                _ => acc,
            };
            acc = new_value;
        }
        acc
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let mut possibilities = DisjointRanges::default();
        possibilities.insert(Range::single(2026));

        for instruction in input.into_iter().rev() {
            let Some(condition) = instruction.condition else {
                let mut map = BTreeMap::new();
                for (lower, upper) in possibilities.ranges {
                    let mut acc = Range { lower, upper };
                    acc.reverse_update(instruction.update);
                    map.insert(acc.lower, acc.upper);
                }
                possibilities = DisjointRanges { ranges: map };
                continue;
            };

            let (check, anti_check, y): (Check, Check, i64) = match condition {
                Condition::Gt(y) => (keep_gt, keep_le, y),
                Condition::Lt(y) => (keep_lt, keep_ge, y),
            };
            let mut new_possibilities = DisjointRanges::default();
            for (lower, upper) in possibilities.ranges {
                let mut acc = Range { lower, upper };
                // Any part of the range that fails the check would have been
                // unchanged by the instruction.
                if let Some(range) = anti_check(acc, y) {
                    new_possibilities.insert(range);
                }
                // Any part of the pre-image that passes the check would
                // also be a possibility.
                acc.reverse_update(instruction.update);
                if let Some(range) = check(acc, y) {
                    new_possibilities.insert(range);
                }
            }
            possibilities = new_possibilities;
        }

        let mut total = 0;
        for (lower, upper) in possibilities.ranges {
            total += (upper - lower + 1) as usize;
        }
        total
    }
}

fn update_value(acc: i64, update: AccUpdate) -> i64 {
    match update {
        AccUpdate::Addition(x) => acc + x,
        AccUpdate::Subtraction(x) => x - acc,
    }
}

fn reverse_update_value(acc: i64, update: AccUpdate) -> i64 {
    match update {
        AccUpdate::Addition(x) => acc - x,
        AccUpdate::Subtraction(x) => x - acc,
    }
}

#[derive(Debug, Default, Clone)]
struct DisjointRanges {
    // Keys are the lower bound, values are the upper bound.
    ranges: BTreeMap<i64, i64>,
}

impl DisjointRanges {
    fn insert(
        &mut self,
        Range {
            mut lower,
            mut upper,
        }: Range,
    ) {
        // If a range starting at or before `lower` overlaps or touches it,
        // extend the new range to include it.
        if let Some((&l, &u)) = self.ranges.range(..=lower).next_back() {
            if u + 1 >= lower {
                lower = l;
                upper = std::cmp::max(upper, u);
            }
        }
        // Absorb every range that starts within [lower, upper + 1].
        let end = upper + 1;
        for (_, u) in self.ranges.extract_if(lower..=end, |_, _| true) {
            upper = std::cmp::max(upper, u);
        }
        self.ranges.insert(lower, upper);
    }
}

// Inclusive range (same as ..=)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    lower: i64,
    upper: i64,
}

impl Range {
    fn single(acc: i64) -> Self {
        Self {
            lower: acc,
            upper: acc,
        }
    }

    fn reverse_update(&mut self, update: AccUpdate) {
        self.lower = reverse_update_value(self.lower, update);
        self.upper = reverse_update_value(self.upper, update);
        if self.upper < self.lower {
            core::mem::swap(&mut self.lower, &mut self.upper);
        }
    }
}

fn keep_ge(range: Range, y: i64) -> Option<Range> {
    if range.upper < y {
        None
    } else {
        Some(Range {
            lower: std::cmp::max(y, range.lower),
            upper: range.upper,
        })
    }
}

fn keep_le(range: Range, y: i64) -> Option<Range> {
    if y < range.lower {
        None
    } else {
        Some(Range {
            lower: range.lower,
            upper: std::cmp::min(y, range.upper),
        })
    }
}

fn keep_gt(range: Range, y: i64) -> Option<Range> {
    keep_ge(range, y + 1)
}

fn keep_lt(range: Range, y: i64) -> Option<Range> {
    keep_le(range, y - 1)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    condition: Option<Condition>,
    update: AccUpdate,
}

impl Instruction {
    fn from_str(line: &str) -> Self {
        let mut remainder = line.trim().trim_prefix("acc = ");
        let update = if let Some(adding) = remainder.strip_prefix("acc + ") {
            let (number, rest) = adding.split_once(' ').unwrap_or((adding, ""));
            remainder = rest;
            AccUpdate::Addition(number.parse().unwrap())
        } else {
            let (number, rest) = remainder.split_once(' ').unwrap();
            remainder = rest.trim_prefix("- acc").trim();
            AccUpdate::Subtraction(number.parse().unwrap())
        };
        let condition = if remainder.is_empty() {
            None
        } else {
            let remainder = remainder.trim_prefix("if acc ");
            let (comparison, number) = remainder.split_once(' ').unwrap();
            if comparison == ">" {
                Some(Condition::Gt(number.parse().unwrap()))
            } else {
                Some(Condition::Lt(number.parse().unwrap()))
            }
        };
        Self { update, condition }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Gt(i64),
    Lt(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccUpdate {
    Addition(i64),
    Subtraction(i64),
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day11_example.txt");

    #[test]
    fn test_part1() {
        let input = Day11::parse_input(EXAMPLE_INPUT);
        let output = Day11::part_1(input);
        assert_eq!(output, 3545);
    }

    #[test]
    fn test_part2() {
        let input = Day11::parse_input(EXAMPLE_INPUT);
        let output = Day11::part_2(input);
        assert_eq!(output, 40);
    }

    #[test]
    fn test_disjoint_ranges() {
        let mut possibilities = DisjointRanges::default();

        possibilities.insert(Range { lower: 3, upper: 5 });
        assert_eq!(possibilities.ranges, [(3, 5)].into_iter().collect());

        possibilities.insert(Range { lower: 5, upper: 7 });
        assert_eq!(possibilities.ranges, [(3, 7)].into_iter().collect());

        possibilities.insert(Range { lower: 8, upper: 9 });
        assert_eq!(possibilities.ranges, [(3, 9)].into_iter().collect());

        possibilities.insert(Range { lower: 1, upper: 5 });
        assert_eq!(possibilities.ranges, [(1, 9)].into_iter().collect());

        possibilities.insert(Range { lower: 0, upper: 1 });
        assert_eq!(possibilities.ranges, [(0, 9)].into_iter().collect());

        possibilities.insert(Range {
            lower: -2,
            upper: -1,
        });
        assert_eq!(possibilities.ranges, [(-2, 9)].into_iter().collect());

        possibilities.insert(Range {
            lower: 20,
            upper: 25,
        });
        assert_eq!(
            possibilities.ranges,
            [(-2, 9), (20, 25)].into_iter().collect()
        );

        possibilities.insert(Range {
            lower: -20,
            upper: -15,
        });
        assert_eq!(
            possibilities.ranges,
            [(-2, 9), (20, 25), (-20, -15)].into_iter().collect()
        );

        possibilities.insert(Range {
            lower: 10,
            upper: 15,
        });
        assert_eq!(
            possibilities.ranges,
            [(-2, 15), (20, 25), (-20, -15)].into_iter().collect()
        );

        possibilities.insert(Range {
            lower: 16,
            upper: 21,
        });
        assert_eq!(
            possibilities.ranges,
            [(-2, 25), (-20, -15)].into_iter().collect()
        );

        possibilities.ranges = [(44, 44), (47, 48), (55, 56)].into_iter().collect();
        possibilities.insert(Range {
            lower: 53,
            upper: 54,
        });
        assert_eq!(
            possibilities.ranges,
            [(44, 44), (47, 48), (53, 56)].into_iter().collect()
        );
    }
}
