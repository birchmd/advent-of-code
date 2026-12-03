use aoc_core::{
    grid::{Grid, Position},
    Solution,
};

pub struct Day3;

const TREE: u8 = b'#';

impl Solution<'_> for Day3 {
    type Input = Grid<u8>;
    type Output1 = u32;
    type Output2 = u32;

    fn parse_input(data: &'_ str) -> Self::Input {
        aoc_core::basic_grid(data)
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        let mut count = 0;
        for x in input.index_range() {
            if input[x] != TREE {
                continue;
            }
            for l in 1.. {
                let Some(corners) = Square::corners(&input, x, (0, l)) else {
                    break;
                };
                if corners.iter().all(|y| input[*y] == TREE) {
                    count += 1;
                }
            }
        }
        count
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let mut count = 0;
        for x in input.index_range() {
            if input[x] != TREE {
                continue;
            }
            for dj in 1.. {
                let Some(corners) = Square::corners(&input, x, (0, dj)) else {
                    break;
                };
                if corners.iter().all(|y| input[*y] == TREE) {
                    count += 1;
                }
                for di in 1.. {
                    let Some(corners) = Square::corners(&input, x, (di, dj)) else {
                        break;
                    };
                    if corners.iter().all(|y| input[*y] == TREE) {
                        count += 1;
                    }
                }
            }
        }
        count
    }
}

struct Square;

impl Square {
    fn corners(grid: &Grid<u8>, base: Position, edge: (isize, isize)) -> Option<[Position; 4]> {
        let ctx = grid.neighbor_context();
        let (di, dj) = edge;
        let a = base;
        let b = ctx.checked_add(a, (di, dj))?;
        let c = ctx.checked_add(a, (-dj, di))?;
        let d = ctx.checked_add(a, (di - dj, di + dj))?;
        Some([a, b, c, d])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day3_example.txt");
    const EXAMPLE_INPUT2: &str = include_str!("res/day3_example_part2.txt");

    #[test]
    fn test_part1() {
        let input = Day3::parse_input(EXAMPLE_INPUT);
        let output = Day3::part_1(input);
        assert_eq!(output, 5);
    }

    #[test]
    fn test_part2() {
        let input = Day3::parse_input(EXAMPLE_INPUT2);
        let output = Day3::part_2(input);
        assert_eq!(output, 6);
    }
}
