use {
    aoc_core::{matrix::IntegerMatrix, Solution},
    std::collections::{BTreeMap, HashSet, VecDeque},
};

pub struct Day6;

impl Solution<'_> for Day6 {
    type Input = BTreeMap<u32, Vec<u32>>;
    type Output1 = u32;
    type Output2 = (usize, usize);

    fn parse_input(data: &'_ str) -> Self::Input {
        let mut result = BTreeMap::new();
        for line in data.lines() {
            let mut tokens = line.trim().split('-');
            let src = tokens.next().unwrap().parse().unwrap();
            for dst in tokens.next().unwrap().split(',') {
                insert_link(&mut result, src, dst.parse().unwrap());
            }
        }
        result
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        input
            .keys()
            .max_by_key(|node| bfs_to_edge(**node, &input))
            .copied()
            .unwrap()
    }

    fn part_2(input: Self::Input) -> Self::Output2 {
        let grid = make_grid(&input);
        compute_coords(&grid, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
    }
}

fn insert_link(graph: &mut BTreeMap<u32, Vec<u32>>, src: u32, dst: u32) {
    graph.entry(src).or_default().push(dst);
    graph.entry(dst).or_default().push(src);
}

fn bfs_to_edge(start: u32, graph: &BTreeMap<u32, Vec<u32>>) -> usize {
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    while let Some((node, d)) = queue.pop_front() {
        if visited.contains(&node) {
            continue;
        }
        visited.insert(node);
        let neighbours = &graph[&node];
        if neighbours.len() < 4 {
            return d;
        }
        for n in neighbours {
            if visited.contains(n) {
                continue;
            }
            queue.push_back((*n, d + 1));
        }
    }
    panic!("Never found the edge");
}

fn make_grid(graph: &BTreeMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
    let size = graph.len().isqrt();
    let mut grid = Vec::with_capacity(size);
    for _ in 0..size {
        grid.push(vec![0; size]);
    }
    let mut placed = HashSet::new();
    let corner = graph
        .iter()
        .find_map(|(node, neighbours)| {
            if neighbours.len() == 2 {
                Some(*node)
            } else {
                None
            }
        })
        .unwrap();

    // Seed with corner
    grid[0][0] = corner;
    grid[0][1] = graph[&corner][0];
    grid[1][0] = graph[&corner][1];
    placed.insert(corner);
    placed.insert(graph[&corner][0]);
    placed.insert(graph[&corner][1]);

    // Fill first row
    for j in 2..size {
        let left = grid[0][j - 1];
        let next = graph[&left]
            .iter()
            .find(|n| !placed.contains(n) && graph[n].len() < 4)
            .unwrap();
        placed.insert(*next);
        grid[0][j] = *next;
    }

    // Fill first column
    for i in 2..size {
        let above = grid[i - 1][0];
        let next = graph[&above]
            .iter()
            .find(|n| !placed.contains(n) && graph[n].len() < 4)
            .unwrap();
        placed.insert(*next);
        grid[i][0] = *next;
    }

    // Fill remainder
    for i in 1..size {
        for j in 1..size {
            let left = grid[i][j - 1];
            let above = grid[i - 1][j];
            let next = graph[&left]
                .iter()
                .find(|n| !placed.contains(n) && graph[n].contains(&above))
                .unwrap();
            placed.insert(*next);
            grid[i][j] = *next;
        }
    }

    grid
}

// There is a linear transformation from the "native" coordinates of
// the known grid to the given imposed coordinates. This looks like
// `f(i, j) = (x0, y0) + i(a, b) + j(c, d)`. We solve for the 6 parameters
// using the given coordinates:
// [x1] = [i1 j1 1] [a ]
// [x2] = [i2 j2 1] [c ]
// [x3] = [i3 j3 1] [x0]
// [y1] = [i1 j1 1] [b ]
// [y2] = [i2 j2 1] [d ]
// [y3] = [i3 j3 1] [y0]
// We can solve all 6 equations together by augmenting the common
// 3x3 matrix with the x and y vectors on the left.
fn compute_coords(
    grid: &[Vec<u32>],
    given: [(u32, (usize, usize)); 3],
    want: u32,
) -> (usize, usize) {
    // Augmented matrix
    let mut matrix = IntegerMatrix {
        rows: vec![vec![0; 5]; 3],
    };
    for (row, (v, (x, y))) in matrix.rows.iter_mut().zip(given) {
        let (i, j) = get_native_coords(grid, v);
        row[0] = i;
        row[1] = j;
        row[2] = 1;
        row[3] = x as i64;
        row[4] = y as i64;
    }
    matrix.partial_row_reduce();
    let a = matrix.rows[0][3];
    let b = matrix.rows[0][4];
    let c = matrix.rows[1][3];
    let d = matrix.rows[1][4];
    let x0 = matrix.rows[2][3];
    let y0 = matrix.rows[2][4];

    let (i, j) = get_native_coords(grid, want);
    let x = x0 + i * a + j * c;
    let y = y0 + i * b + j * d;

    (x as usize, y as usize)
}

fn get_native_coords(grid: &[Vec<u32>], x: u32) -> (i64, i64) {
    for (i, row) in grid.iter().enumerate() {
        for (j, y) in row.iter().enumerate() {
            if x == *y {
                return (i as i64, j as i64);
            }
        }
    }
    panic!("{x} not in grid");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day6_example.txt");

    #[test]
    fn test_part1() {
        let input = Day6::parse_input(EXAMPLE_INPUT);
        let output = Day6::part_1(input);
        assert_eq!(output, 6);
    }

    #[test]
    fn test_part2() {
        let input = Day6::parse_input(EXAMPLE_INPUT);
        let grid = make_grid(&input);
        let output = compute_coords(&grid, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7);
        assert_eq!(output, (12, 22));
    }
}
