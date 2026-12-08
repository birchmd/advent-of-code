use aoc_core::Solution;

const START_OFFSET: usize = 100_000_000_000_000;

pub struct Day8;

impl Solution<'_> for Day8 {
    type Input = PasswordParameters;
    type Output1 = String;
    type Output2 = String;

    fn parse_input(data: &'_ str) -> Self::Input {
        let mut parameters = data.lines().map(|l| l.split(':').nth(1).unwrap().trim());
        let seed = parameters.next().unwrap().into();
        let start = parameters.next().unwrap().parse().unwrap();
        let length = parameters.next().unwrap().parse().unwrap();
        PasswordParameters {
            seed,
            start,
            length,
        }
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        let mut string = input.seed;
        let mut step = 1;
        let password_start = input.start - 1;
        let password_end = password_start + input.length;
        while string.len() < password_end {
            string.push_str(&compute_extension(&string, step));
            step += 1;
        }
        string[password_start..password_end].into()
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        // Step `n` begins by referencing index `2 * (n - 1)` and counts down until index `n - 1`.
        // The total length of the extension produced by steps up to (and including) `n` is the sum
        // of the natural numbers `1 + 2 + ... + n`, i.e. `n * (n + 1) / 2`. Therefore the total length
        // of the string after step `n` is `seed.len() + n * (n + 1) / 2`. An index `i` belongs to
        // step `n` if `(n - 1) * n / 2 <= i - seed.len() < n * (n + 1) / 2`. The left half of
        // this inequality together with the first sentence above means that we can map the index
        // back to what is references by calculating `2 * n - 2 + seed.len() + (n - 1) * n / 2 - i`.
        // By iterating this process we can map each raw index back to an index in the seed string.

        let password_start = input.start - 1 + START_OFFSET;
        let password_end = password_start + input.length;
        let seed: Vec<char> = input.seed.chars().collect();
        let mut output = String::with_capacity(input.length);

        for i in password_start..password_end {
            let c = seed[map_index(i, seed.len())];
            output.push(c);
        }

        output
    }
}

fn compute_step(i: usize, seed_len: usize) -> usize {
    if i < seed_len {
        return 0;
    }
    let desc = 8 * (i - seed_len) + 1;
    let lower_bound = desc.isqrt().saturating_sub(1) / 2;
    let goal = 2 * (i - seed_len);
    for n in lower_bound.. {
        let n2 = n * n;
        if n2 - n <= goal && goal < n2 + n {
            return n;
        }
    }
    unreachable!()
}

fn map_index(mut i: usize, seed_len: usize) -> usize {
    loop {
        if i < seed_len {
            return i;
        }
        let n = compute_step(i, seed_len);
        i = 2 * n - 2 + seed_len + (n - 1) * n / 2 - i;
    }
}

fn compute_extension(string: &str, step: usize) -> String {
    let start = step - 1;
    let end = start + step;
    string[start..end].chars().rev().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordParameters {
    seed: String,
    start: usize,
    length: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day8_example.txt");

    #[test]
    fn test_part1() {
        let input = Day8::parse_input(EXAMPLE_INPUT);
        let output = Day8::part_1(input);
        assert_eq!(output, "dceacbed");
    }

    #[test]
    fn test_part2() {
        let input = Day8::parse_input(EXAMPLE_INPUT);
        let output = Day8::part_2(input);
        assert_eq!(output, "edebcaac");
    }

    #[test]
    fn test_compute_step() {
        assert_eq!(compute_step(23, 7), 6);
        assert_eq!(compute_step(10, 7), 3);
        assert_eq!(compute_step(1, 7), 0);
        assert_eq!(compute_step(16, 4), 5);
        assert_eq!(compute_step(8, 4), 3);
        assert_eq!(compute_step(4, 4), 1);
        assert_eq!(compute_step(0, 4), 0);
    }
}
