use aoc_core::{grid::Grid, Solution};

// Represent cardinal directions using bit-sets
const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;
const DIRS: [(u8, isize, isize); 4] = [(N, -1, 0), (E, 0, 1), (S, 1, 0), (W, 0, -1)];

pub struct Day9;

impl Solution<'_> for Day9 {
    type Input = Grid<u16>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse_input(data: &'_ str) -> Self::Input {
        let all_traces: u16 = [N | S, W | E, S | E, S | W, N | E, N | W]
            .iter()
            .fold(0, |acc, &m| acc | (1 << m));

        // Represent the input as a grid of bitsets (`u16` values).
        // The bitsets contain the possible connected directions
        // (it can represent all 2^4 = 16 possible combinations of
        // directions, but only the combinations with exactly 2 directions
        // are important to the problem).
        aoc_core::create_grid(data, |c| match c {
            b'.' => all_traces,
            _ => 1u16 << mask_of(c).unwrap(),
        })
    }

    fn part_1(mut input: Self::Input) -> Self::Output1 {
        propagate(&mut input);
        compute_time(&input)
    }

    fn part_2(mut input: Self::Input) -> Self::Output2 {
        propagate(&mut input);
        let ansewer = solve(input).unwrap();
        compute_time(&ansewer)
    }
}

fn compute_time(grid: &Grid<u16>) -> u64 {
    let mut total = 0;
    for (i, j) in grid.index_range() {
        let ch = match decided(grid[(i, j)]) {
            Some(m) => char_of(m),
            None => b'.',
        };
        let base = match ch {
            b'|' => 2,
            b'-' => 3,
            b'F' => 5,
            b'7' => 7,
            b'L' => 11,
            b'J' => 13,
            _ => 0,
        };
        let index_cost = 1 + i + 1000 * j;
        total += base * (index_cost as u64);
    }
    total
}

fn opp(d: u8) -> u8 {
    ((d << 2) | (d >> 2)) & 15
}

fn mask_of(ch: u8) -> Option<u8> {
    Some(match ch {
        b'#' => 0,
        b'|' => N | S,
        b'-' => W | E,
        b'F' => S | E,
        b'7' => S | W,
        b'L' => N | E,
        b'J' => N | W,
        _ => return None,
    })
}

fn char_of(mask: u8) -> u8 {
    match mask {
        0 => b'#',
        m if m == N | S => b'|',
        m if m == W | E => b'-',
        m if m == S | E => b'F',
        m if m == S | W => b'7',
        m if m == N | E => b'L',
        m if m == N | W => b'J',
        _ => panic!("Unexpected mask"),
    }
}

// Returns the mask representing the
// decided connections, or `None` if
// multiple possibilties still remain.
fn decided(tile: u16) -> Option<u8> {
    if tile.count_ones() == 1 {
        Some(tile.trailing_zeros() as u8)
    } else {
        None
    }
}

// Figure out which connections are forced based on the known ones
// and the constraint that each tile have exactly two connections.
// Returns `false` if the known tiles are inconsistent.
fn propagate(grid: &mut Grid<u16>) -> bool {
    let nc = grid.neighbor_context();
    loop {
        let mut changed = false;
        for x in grid.index_range() {
            let old = grid[x];
            let mut new = old;
            for m in 0..16u8 {
                if old & (1 << m) == 0 {
                    continue;
                }
                let mut ok = true;
                for &(d, dr, dc) in &DIRS {
                    let nb = nc.checked_add(x, (dr, dc)).map_or(1, |y| grid[y]);
                    let has = m & d != 0;
                    // Neighbour needs a candidate that agrees on the shared edge.
                    let agrees =
                        (0..16u8).any(|n| nb & (1 << n) != 0 && ((n & opp(d)) != 0) == has);
                    if !agrees {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    new &= !(1 << m);
                }
            }
            if new == 0 {
                return false;
            }
            if new != old {
                grid[x] = new;
                changed = true;
            }
        }
        if !changed {
            return true;
        }
    }
}

// False if some fully-decided closed loop has length != total trace count.
fn loops_ok(grid: &Grid<u16>) -> bool {
    let nc = grid.neighbor_context();
    let total = grid.rows.iter().flatten().filter(|t| **t != 1).count();
    let mut visited = Grid {
        rows: vec![vec![false; grid.n_cols()]; grid.n_rows()],
    };
    for x in grid.index_range() {
        if visited[x] {
            continue;
        }
        let m = match decided(grid[x]) {
            Some(m) if m != 0 => m,
            _ => continue,
        };
        // Walk from `start` in the first direction of its mask.
        let mut dir = DIRS.iter().find(|d| m & d.0 != 0).unwrap().0;
        let mut y = x;
        let mut len = 0usize;
        visited[x] = true;
        let closed = loop {
            let &(_, dr, dc) = DIRS.iter().find(|d| d.0 == dir).unwrap();
            y = nc.checked_add(y, (dr, dc)).unwrap();
            len += 1;
            if y == x {
                break true;
            }
            visited[y] = true;
            match decided(grid[y]) {
                Some(n) if n & opp(dir) != 0 => dir = n & !opp(dir),
                _ => break false,
            }
        };
        if closed && len != total {
            return false;
        }
    }
    true
}

// DFS where the search preferrs to focus on cells that have fewer
// possibilities.
fn solve(start: Grid<u16>) -> Option<Grid<u16>> {
    let mut stack: Vec<Grid<u16>> = vec![start];

    while let Some(mut grid) = stack.pop() {
        if !propagate(&mut grid) || !loops_ok(&grid) {
            continue; // dead end: backtrack by simply popping the next state
        }

        // Pick the undecided cell with fewest candidates.
        let pick = grid
            .index_range()
            .filter(|&x| grid[x].count_ones() > 1)
            .min_by_key(|&x| grid[x].count_ones());

        match pick {
            None => return Some(grid), // fully decided; loops_ok guarantees a single circuit
            Some(x) => {
                // Push candidates in reverse so the lowest mask is explored first.
                for m in (0..16u8).rev() {
                    if grid[x] & (1 << m) != 0 {
                        let mut next = grid.clone();
                        next[x] = 1 << m;
                        stack.push(next);
                    }
                }
            }
        }
    }
    panic!("Failed to solve")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day9_example.txt");

    #[test]
    fn test_part1() {
        let input = Day9::parse_input(EXAMPLE_INPUT);
        let output = Day9::part_1(input);
        assert_eq!(output, 1853455);
    }

    #[test]
    fn test_part2() {
        let input = Day9::parse_input(EXAMPLE_INPUT);
        let output = Day9::part_2(input);
        assert_eq!(output, 2663193);
    }
}
