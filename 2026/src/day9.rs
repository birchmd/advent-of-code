use {
    aoc_core::{
        create_grid,
        grid::{Grid, Position},
        Solution,
    },
    std::{
        cell::RefCell,
        collections::{BTreeSet, HashMap},
        rc::Rc,
    },
};

// Represent cardinal directions using bit-sets
const E: u8 = 1;
const N: u8 = 2;
const W: u8 = 4;
const S: u8 = 8;

// All directions in the bit-set
const FULL: u8 = E + N + W + S;

const DIRS: [u8; 4] = [E, N, W, S];
const CONNECTIONS: [u8; 6] = [N + S, E + W, E + S, W + S, E + N, W + N];
const BASE_PRINT_TIME: [u64; 6] = [2, 3, 5, 7, 11, 13];

pub struct Day9;

impl Solution<'_> for Day9 {
    type Input = Grid<Tile>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse_input(data: &'_ str) -> Self::Input {
        create_grid(data, Tile::from_char)
    }

    fn part_1(mut input: Self::Input) -> Self::Output1 {
        solve(&mut input, false);
        compute_time(&input)
    }

    fn part_2(mut input: Self::Input) -> Self::Output2 {
        solve(&mut input, true);
        compute_time(&input)
    }
}

fn solve(grid: &mut Grid<Tile>, track_connections: bool) {
    let mut dirty: BTreeSet<Position> = BTreeSet::new();
    let mut unsolved: BTreeSet<Position> = BTreeSet::new();
    let components = Components::default();
    for position in grid.index_range() {
        let tile = &grid[position];
        if tile.inner.borrow().possible.len() == 1 {
            dirty.insert(position);
        }
        if !tile.inner.borrow().is_obstruction {
            components.insert(position, Component::single(position));
            unsolved.insert(position);
        }
    }
    let n_rows = grid.n_rows();
    let n_cols = grid.n_cols();
    for j in 0..n_cols {
        // Implicit wall above the top row and below the bottom row
        let position = (0, j);
        grid[position].add_walls(N);
        dirty.insert(position);

        let position = (n_rows - 1, j);
        grid[position].add_walls(S);
        dirty.insert(position);
    }
    for i in 0..n_rows {
        // Implicit wall to the left of first column and right of last column
        let position = (i, 0);
        grid[position].add_walls(W);
        dirty.insert(position);

        let position = (i, n_cols - 1);
        grid[position].add_walls(E);
        dirty.insert(position);
    }

    while let Some(position) = dirty.pop_first() {
        let tile = &grid[position];
        let (added_walls, added_connections) = tile.apply_constraints();
        for dir in DIRS {
            if added_walls & dir > 0 {
                let x = offset_dir(position, dir);
                grid[x].add_walls(opposite_dir(dir));
                dirty.insert(x);
            }
            if added_connections & dir > 0 {
                let x = offset_dir(position, dir);
                grid[x].add_connections(opposite_dir(dir));
                dirty.insert(x);
                if track_connections {
                    let my_comp = components.get(&position);
                    let other_comp = components.get(&x);
                    if my_comp.len() < components.len() {
                        my_comp.append(&other_comp);
                        other_comp.for_each(|y| {
                            components.insert(*y, my_comp.clone());
                        });
                    }
                }
            }
        }
        if tile.inner.borrow().possible.len() == 1 && tile.inner.borrow().connections > 0 {
            unsolved.remove(&position);
            components.remove(&position).discard(&position);
        }
        if track_connections && !unsolved.is_empty() && dirty.is_empty() {
            // Avoid premature closing by putting walls between same-component tiles
            for &position in &unsolved {
                let tile = &grid[position];
                let my_comp = components.get(&position);
                for dir in DIRS {
                    if (dir & tile.inner.borrow().walls > 0)
                        || (dir & tile.inner.borrow().connections > 0)
                    {
                        continue;
                    }
                    let x = offset_dir(position, dir);
                    if my_comp == components.get(&x) && my_comp.len() < components.len() {
                        tile.add_walls(dir);
                        dirty.insert(position);
                        let other_tile = &grid[x];
                        other_tile.add_walls(opposite_dir(dir));
                        dirty.insert(x);
                    }
                }
            }
        }
    }
}

fn compute_time(grid: &Grid<Tile>) -> u64 {
    let mut total = 0;
    for (i, j) in grid.index_range() {
        let base = grid[(i, j)].base_print_time();
        let index_cost = 1 + i + 1000 * j;
        total += base * (index_cost as u64);
    }
    total
}

const fn opposite_dir(d: u8) -> u8 {
    match d {
        N => S,
        S => N,
        E => W,
        W => E,
        _ => panic!("Not pure direction"),
    }
}

const fn offset_dir((i, j): Position, dir: u8) -> Position {
    match dir {
        N => (i - 1, j),
        S => (i + 1, j),
        E => (i, j + 1),
        W => (i, j - 1),
        _ => panic!("Not pure direction"),
    }
}

// Convert connection characters to the bitset
// of directions they connect.
const fn char_to_dir(c: u8) -> u8 {
    match c {
        b'-' => E + W,
        b'|' => N + S,
        b'F' => E + S,
        b'J' => W + N,
        b'7' => W + S,
        b'L' => E + N,
        b'#' | b'.' => 0,
        _ => panic!("Unknown character"),
    }
}

#[derive(Default)]
struct Components {
    inner: RefCell<HashMap<Position, Component>>,
}

impl Components {
    fn insert(&self, position: Position, component: Component) {
        self.inner.borrow_mut().insert(position, component);
    }

    fn get(&self, position: &Position) -> Component {
        self.inner.borrow().get(position).unwrap().clone()
    }

    fn len(&self) -> usize {
        self.inner.borrow().len()
    }

    fn remove(&self, position: &Position) -> Component {
        self.inner.borrow_mut().remove(position).unwrap()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Component {
    inner: Rc<RefCell<BTreeSet<Position>>>,
}

impl Component {
    fn single(position: Position) -> Self {
        let set = [position].into_iter().collect();
        Self {
            inner: Rc::new(RefCell::new(set)),
        }
    }

    fn len(&self) -> usize {
        self.inner.borrow().len()
    }

    fn append(&self, other: &Self) {
        for position in other.inner.borrow().iter().copied() {
            self.inner.borrow_mut().insert(position);
        }
    }

    fn discard(&self, position: &Position) {
        self.inner.borrow_mut().remove(position);
    }

    fn for_each<F>(&self, f: F)
    where
        F: Fn(&Position),
    {
        for position in self.inner.borrow().iter() {
            f(position);
        }
    }
}

#[derive(Debug, Clone)]
pub struct Tile {
    inner: RefCell<InnerTile>,
}

impl Tile {
    fn from_char(c: u8) -> Self {
        let inner = InnerTile::from_char(c);
        Self {
            inner: RefCell::new(inner),
        }
    }

    fn base_print_time(&self) -> u64 {
        self.inner.borrow().base_print_time()
    }

    fn add_walls(&self, dirs: u8) {
        self.inner.borrow_mut().add_walls(dirs);
    }

    fn add_connections(&self, dirs: u8) {
        self.inner.borrow_mut().add_connections(dirs);
    }

    fn apply_constraints(&self) -> (u8, u8) {
        self.inner.borrow_mut().apply_constraints()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InnerTile {
    // Directions we cannot connect in
    walls: u8,
    // Directions we are connected in
    connections: u8,
    // Directions we could possibly connect in
    possible: BTreeSet<u8>,
    is_obstruction: bool,
}

impl InnerTile {
    fn from_char(c: u8) -> Self {
        let dirs = char_to_dir(c);
        let walls = 0;
        let connections = 0;
        let is_obstruction = c == b'#';
        let possible: BTreeSet<u8> = match c {
            b'.' => CONNECTIONS.into_iter().collect(),
            b'#' => [0].into_iter().collect(),
            _ => [dirs].into_iter().collect(),
        };
        Self {
            walls,
            connections,
            possible,
            is_obstruction,
        }
    }

    fn base_print_time(&self) -> u64 {
        for (d, t) in CONNECTIONS.into_iter().zip(BASE_PRINT_TIME) {
            if d == self.connections {
                return t;
            }
        }
        0
    }

    fn add_walls(&mut self, dirs: u8) {
        self.walls |= dirs;
    }

    fn add_connections(&mut self, dirs: u8) {
        self.connections |= dirs;
    }

    fn apply_constraints(&mut self) -> (u8, u8) {
        self.possible = self
            .possible
            .iter()
            .copied()
            .filter(|p| (p & self.walls == 0) && (p & self.connections) == self.connections)
            .collect();
        let new_walls = FULL & !(self.possible.iter().copied().reduce(|a, b| a | b).unwrap());
        let new_connections = self.possible.iter().copied().reduce(|a, b| a & b).unwrap();
        let added_walls = new_walls & !self.walls;
        let added_connections = new_connections & !self.connections;
        self.walls = new_walls;
        self.connections = new_connections;
        (added_walls, added_connections)
    }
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
