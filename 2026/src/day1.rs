use aoc_core::Solution;

pub struct Day1;

impl Solution<'_> for Day1 {
    type Input = Vec<u32>;
    type Output1 = u32;
    type Output2 = u32;

    fn parse_input(data: &'_ str) -> Self::Input {
        todo!()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        todo!()
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        todo!()
    }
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
