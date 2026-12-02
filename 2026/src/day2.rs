use aoc_core::Solution;

pub struct Day2;

impl Solution<'_> for Day2 {
    type Input = Vec<Colour>;
    type Output1 = u32;
    type Output2 = u32;

    fn parse_input(data: &'_ str) -> Self::Input {
        data.trim().bytes().map(Colour::from_char).collect()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        total_distance(&input)
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        longest_distance(&input)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Colour {
    fn from_char(c: u8) -> Self {
        match c {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => panic!("Unexpected colour"),
        }
    }

    fn as_i8(self) -> i8 {
        self as i8
    }

    fn next(self) -> Self {
        match self {
            Self::Red => Self::Violet,
            Self::Orange => Self::Red,
            Self::Yellow => Self::Orange,
            Self::Green => Self::Yellow,
            Self::Blue => Self::Green,
            Self::Violet => Self::Blue,
        }
    }
}

fn total_distance(stops: &[Colour]) -> u32 {
    let mut result = 0;
    let mut current = Colour::Red.as_i8();
    for stop in stops {
        let next = stop.as_i8();
        let mut delta = next - current;
        if delta < 1 {
            delta += 6;
        }
        debug_assert!(delta > 0);
        current = next;
        result += delta as u32;
    }
    result
}

fn longest_distance(input: &[Colour]) -> u32 {
    let mut result = 0;
    let counts = aoc_core::count_distinct(input);

    result += 6 * counts.get(&Colour::Red).copied().unwrap_or(0);

    let mut current = Colour::Red;
    let mut next = current.next();
    let mut delta = 5;
    while next != Colour::Red {
        match counts.get(&next) {
            None => {
                next = next.next();
                delta -= 1;
            }
            Some(count) => {
                result += delta + 6 * (count - 1);
                current = next;
                delta = 5;
                next = current.next();
            }
        }
    }

    result as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        check_part1("roygbv", 11);
        check_part1("vbgyor", 30);
        check_part1("vvvvvv", 35);
    }

    #[test]
    fn test_part2() {
        check_part2("vrvbvg", 33);
        check_part2("groovyyoyo", 55);
        check_part2("roygbvroygbvroygbv", 103);
    }

    fn check_part1(input: &str, expected: u32) {
        check(input, expected, Day2::part_1);
    }

    fn check_part2(input: &str, expected: u32) {
        check(input, expected, Day2::part_2);
    }

    fn check(input: &str, expected: u32, f: fn(Vec<Colour>) -> u32) {
        let input = Day2::parse_input(input);
        let output = f(input);
        assert_eq!(output, expected);
    }
}
