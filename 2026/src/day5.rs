use {aoc_core::Solution, std::collections::HashSet};

pub struct Day5;

impl Solution<'_> for Day5 {
    type Input = Vec<Button>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse_input(data: &'_ str) -> Self::Input {
        data.trim().split(' ').map(Button::from_str).collect()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        let mut values: HashSet<u64> = HashSet::new();
        let mut stack: Vec<Node> = vec![Node::default()];

        while let Some(node) = stack.pop() {
            values.insert(node.display.to_u64());
            if node.n_presses < 3 {
                for b in &input {
                    stack.push(node.press(*b).expect("Always less than 4 digits in part 1"));
                }
            }
        }

        values.iter().copied().sum()
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let mut values: HashSet<u64> = HashSet::new();
        let mut stack: Vec<Node> = vec![Node::default()];

        while let Some(node) = stack.pop() {
            if !values.insert(node.display.to_u64()) {
                continue;
            }
            for b in &input {
                if let Some(new_node) = node.press(*b) {
                    stack.push(new_node);
                }
            }
        }

        values.iter().copied().sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Backspace,
}

impl Button {
    fn from_str(input: &str) -> Self {
        if input == "[oct]" {
            return Self::Oct;
        }
        if input == "[bksp]" {
            return Self::Backspace;
        }
        let input = input.trim_prefix('[').trim_suffix(']');
        if input.contains("->") {
            let src: u8 = input[0..1].parse().unwrap();
            let dst: u8 = input[3..4].parse().unwrap();
            return Self::Replace(src, dst);
        }
        if input.starts_with('*') {
            let value: u8 = input[1..2].parse().unwrap();
            return Self::Multiply(value);
        }
        if input.starts_with('/') {
            let value: u8 = input[1..2].parse().unwrap();
            return Self::Divide(value);
        }
        let value: u8 = input[0..1].parse().unwrap();
        Self::Append(value)
    }
}

#[derive(Debug, Clone, Default)]
struct Node {
    display: MicrowaveDisplay,
    n_presses: usize,
}

impl Node {
    fn press(&self, button: Button) -> Option<Self> {
        let mut result = self.clone();
        result.n_presses += 1;
        match button {
            Button::Append(d) => result.display.append(d),
            Button::Multiply(d) => result.display.multiply(d),
            Button::Divide(d) => result.display.divide(d),
            Button::Replace(src, dst) => result.display.replace(src, dst),
            Button::Oct => result.display.oct(),
            Button::Backspace => result.display.backspace(),
        }
        if result.display.digits.len() > 4 {
            None
        } else {
            Some(result)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MicrowaveDisplay {
    digits: Vec<u8>,
}

impl Default for MicrowaveDisplay {
    fn default() -> Self {
        Self::new()
    }
}

impl MicrowaveDisplay {
    fn new() -> Self {
        Self { digits: vec![0] }
    }

    fn append(&mut self, digit: u8) {
        if self.digits.len() == 1 && self.digits[0] == 0 {
            self.digits[0] = digit;
        } else {
            self.digits.push(digit);
        }
    }

    fn backspace(&mut self) {
        self.digits.pop();
        if self.digits.is_empty() {
            self.digits.push(0);
        }
    }

    fn multiply(&mut self, digit: u8) {
        let mut carry = 0;
        for d in self.digits.iter_mut().rev() {
            let result = *d * digit + carry;
            carry = result / 10;
            *d = result % 10;
        }
        if carry != 0 {
            self.digits.insert(0, carry);
        }
    }

    fn divide(&mut self, digit: u8) {
        let value = self.to_u64();
        let digit: u64 = digit.into();
        self.copy_from_u64(value / digit, 10);
    }

    fn replace(&mut self, src: u8, dst: u8) {
        for d in self.digits.iter_mut() {
            if d == &src {
                *d = dst;
            }
        }
    }

    fn oct(&mut self) {
        let value = self.to_u64();
        self.copy_from_u64(value, 8);
    }

    fn to_u64(&self) -> u64 {
        let mut result: u64 = 0;
        let mut multiplier: u64 = 10u64.pow((self.digits.len() - 1) as u32);

        for d in self.digits.iter().copied() {
            let d: u64 = d.into();
            result += d * multiplier;
            multiplier /= 10;
        }

        result
    }

    fn copy_from_u64(&mut self, mut value: u64, base: u64) {
        self.digits.clear();
        if value == 0 {
            self.digits.push(0);
            return;
        }
        while value != 0 {
            let d = (value % base) as u8;
            self.digits.push(d);
            value /= base;
        }
        self.digits.reverse();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day5_example.txt");

    #[test]
    fn test_part1() {
        let input = Day5::parse_input(EXAMPLE_INPUT);
        let output = Day5::part_1(input);
        assert_eq!(output, 4268);
    }

    #[test]
    fn test_part2() {
        let input = Day5::parse_input(EXAMPLE_INPUT);
        let output = Day5::part_2(input);
        assert_eq!(output, 35332647);
    }

    #[test]
    fn test_from_u64() {
        let x = 123;
        let mut d = MicrowaveDisplay::new();
        d.copy_from_u64(x, 10);
        assert_eq!(
            d,
            MicrowaveDisplay {
                digits: vec![1, 2, 3]
            }
        );
        assert_eq!(d.to_u64(), x);
    }

    #[test]
    fn test_oct() {
        let mut d = MicrowaveDisplay::new();
        d.copy_from_u64(123, 10);
        d.oct();
        assert_eq!(d.to_u64(), 173);
        d.oct();
        assert_eq!(d.to_u64(), 255);
    }

    #[test]
    fn test_multiply() {
        let mut d = MicrowaveDisplay::new();
        d.copy_from_u64(743, 10);
        d.multiply(6);
        assert_eq!(d.to_u64(), 743 * 6);
    }
}
