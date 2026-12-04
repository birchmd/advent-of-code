use std::collections::HashSet;

use aoc_core::Solution;

pub struct Day4;

impl Solution<'_> for Day4 {
    type Input = Vec<Barcode>;
    type Output1 = u32;
    type Output2 = u32;

    fn parse_input(data: &'_ str) -> Self::Input {
        data.lines()
            .map(|l| {
                let inner = l.trim().bytes().map(Colour::from_char).collect();
                Barcode { inner }
            })
            .collect()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        input.iter().map(num_instructions).sum()
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let big_barcode = input.into_iter().reduce(Barcode::concat).unwrap();
        num_instructions(&big_barcode)
    }
}

fn num_instructions(barcode: &Barcode) -> u32 {
    let known_colours: HashSet<Colour> = barcode
        .inner
        .iter()
        .copied()
        .filter(|c| c != &Colour::Unknown)
        .collect();
    if known_colours.len() < 2 {
        return 1;
    }
    let total_len = barcode.inner.len();
    'outer: for rep_len in 2..total_len {
        let mut rep_unit = vec![Colour::Unknown; rep_len];
        for (i, actual_colour) in barcode.inner.iter().copied().enumerate() {
            let rep_index = i % rep_len;
            let expected_colour = rep_unit[rep_index];
            if expected_colour == Colour::Unknown {
                rep_unit[rep_index] = actual_colour;
            } else if actual_colour != Colour::Unknown && expected_colour != actual_colour {
                continue 'outer;
            }
        }
        return rep_len as u32;
    }
    total_len as u32
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Barcode {
    inner: Vec<Colour>,
}

impl Barcode {
    fn concat(self, other: Self) -> Self {
        Self {
            inner: [self.inner, other.inner].concat(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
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
            b'?' => Self::Unknown,
            _ => panic!("Unexpected colour"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day4_example.txt");

    #[test]
    fn test_part1() {
        let input = Day4::parse_input(EXAMPLE_INPUT);
        let output = Day4::part_1(input);
        assert_eq!(output, 31);
    }

    #[test]
    fn test_part2() {
        let input = Day4::parse_input(EXAMPLE_INPUT);
        let output = Day4::part_2(input);
        assert_eq!(output, 16);
    }

    #[test]
    fn test_num_instructions() {
        check_num_instructions("rgbrgbrgbr", 3);
        check_num_instructions("?rv", 2);
        check_num_instructions("o??v???y", 5);
        check_num_instructions("??bg?v??", 4);
        check_num_instructions("??b????", 1);
        check_num_instructions("???", 1);
    }

    fn check_num_instructions(input: &str, expected: u32) {
        assert_eq!(
            num_instructions(&make_barcode(input)),
            expected,
            "Incorrect result for {input}"
        );
    }

    fn make_barcode(s: &str) -> Barcode {
        let inner = s.bytes().map(Colour::from_char).collect();
        Barcode { inner }
    }
}
