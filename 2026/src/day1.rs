use aoc_core::Solution;

pub struct Day1;

impl Solution<'_> for Day1 {
    type Input = Vec<u32>;
    type Output1 = u32;
    type Output2 = u32;

    fn parse_input(data: &'_ str) -> Self::Input {
        data.lines().map(|line| line.parse().unwrap()).collect()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        let sorted = sort_by_count(&input);
        let n = sorted.len();
        sorted[n - 1] * sorted[n - 2] * sorted[n - 3]
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let sorted = sort_by_count(&input);
        sorted[0] * sorted[1] * sorted[2]
    }
}

fn sort_by_count(input: &[u32]) -> Vec<u32> {
    let counts = aoc_core::count_distinct(input);
    let mut result: Vec<u32> = counts.keys().map(|k| **k).collect();
    result.sort_unstable_by_key(|x| counts[x]);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day1_example.txt");

    #[test]
    fn test_part1() {
        let input = Day1::parse_input(EXAMPLE_INPUT);
        let output = Day1::part_1(input);
        assert_eq!(output, 186276);
    }

    #[test]
    fn test_part2() {
        let input = Day1::parse_input(EXAMPLE_INPUT);
        let output = Day1::part_2(input);
        assert_eq!(output, 193050);
    }
}
