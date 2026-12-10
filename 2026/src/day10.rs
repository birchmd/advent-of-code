use {
    aoc_core::{
        grid::{Grid, Position},
        Solution,
    },
    std::collections::{HashSet, VecDeque},
};

pub struct Day10;

impl Solution<'_> for Day10 {
    type Input = Vec<Grid<u8>>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse_input(data: &'_ str) -> Self::Input {
        aoc_core::blocks(data).map(aoc_core::basic_grid).collect()
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        let mut total = 1;
        for grid in input {
            let steps: u64 = find_robots(&grid)
                .map(|start| bfs_single_robot(start, &grid))
                .sum();
            total *= steps;
        }
        total
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let mut total = 1;
        for grid in input {
            let steps = bfs_all_robots(find_robots(&grid).collect(), &grid);
            total *= steps;
        }
        total
    }
}

fn find_robots<'a>(grid: &'a Grid<u8>) -> impl Iterator<Item = Position> + 'a {
    grid.index_range().filter(|x| grid[*x] == b'@')
}

fn bfs_single_robot(start: Position, grid: &Grid<u8>) -> u64 {
    let nc = grid.neighbor_context();
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back((start, 0));
    while let Some((position, distance)) = queue.pop_front() {
        if grid[position] == b'S' {
            return distance;
        }
        if visited.contains(&position) {
            continue;
        }
        visited.insert(position);
        for x in nc.cardinal_neighbors_of(position) {
            if grid[x] != b'#' && !visited.contains(&x) {
                queue.push_back((x, distance + 1));
            }
        }
    }
    panic!("Failed to find shelter!");
}

fn bfs_all_robots(start: Vec<Position>, grid: &Grid<u8>) -> u64 {
    let nc = grid.neighbor_context();
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back((start, 0));
    while let Some((positions, distance)) = queue.pop_front() {
        if positions.iter().all(|x| grid[*x] == b'S') {
            return distance;
        }
        if visited.contains(&positions) {
            continue;
        }
        visited.insert(positions.clone());
        for dir in nc.cardinal_directions() {
            let new_positions: Vec<Position> = positions
                .iter()
                .map(|&x| {
                    let y = dir(x).unwrap_or(x);
                    if grid[y] != b'#' {
                        y
                    } else {
                        x
                    }
                })
                .collect();
            if !visited.contains(&new_positions) {
                queue.push_back((new_positions, distance + 1));
            }
        }
    }
    panic!("Failed to find shelter!");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day10_example.txt");

    #[test]
    fn test_part1() {
        let input = Day10::parse_input(EXAMPLE_INPUT);
        let output = Day10::part_1(input);
        assert_eq!(output, 48384);
    }

    #[test]
    fn test_part2() {
        let input = Day10::parse_input(EXAMPLE_INPUT);
        let output = Day10::part_2(input);
        assert_eq!(output, 21 * 16 * 34);
    }
}
