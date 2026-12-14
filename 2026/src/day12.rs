use {
    aoc_core::{
        grid::{dijkstra_shortest_path, Grid, Position, SignedPosition},
        MerryChristmas, Solution,
    },
    std::collections::{HashMap, HashSet, VecDeque},
};

const DIRS: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];
const DELTAS: [SignedPosition; 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const WALL: u8 = b'#';

type ShortestPaths = HashMap<DirectionPair, u64>;

pub struct Day12;

impl Solution<'_> for Day12 {
    type Input = HashMap<u8, Room>;
    type Output1 = u64;
    type Output2 = MerryChristmas;

    fn parse_input(data: &'_ str) -> Self::Input {
        let mut map = HashMap::new();
        let mut iter = aoc_core::blocks(data).filter_map(|block| {
            let block = block.trim();
            if block.is_empty() {
                None
            } else {
                Some(block)
            }
        });
        while let Some(title) = iter.next() {
            let label = title.trim_prefix("Room \"").bytes().next().unwrap();
            let recursive = aoc_core::basic_grid(iter.next().unwrap());
            let mundane = aoc_core::basic_grid(iter.next().unwrap());
            let room = Room::new(recursive, mundane);
            map.insert(label, room);
        }
        map
    }

    fn part_1(input: Self::Input) -> Self::Output1 {
        // Every mundane room has exactly one entrance/exit on each side.
        // And they are always in the same place (so they will line up).
        // First we calculate the shortest distance between each pair of sides
        // (taking into account that not all pairs will connect).
        //
        // Similarly, for the recursive rooms we assume they use the same
        // entrance/exit tiles on each side. We again need to calculate the shortest
        // distance between pairs of sides, but this time assuming weights from
        // the previous layer of recursion.

        let openings = {
            let tmp = find_openings(&input[&b'T'].mundane);
            DIRS.into_iter().zip(tmp).collect()
        };
        let mundane_shortest: HashMap<u8, ShortestPaths> = input
            .iter()
            .map(|(label, room)| {
                let paths = solve_mundane(&room.mundane, &openings);
                (*label, paths)
            })
            .collect();
        let mut shortest_paths = mundane_shortest;
        for _ in 0..9 {
            shortest_paths = input
                .iter()
                .map(|(label, room)| {
                    let paths = solve_recursive(&room.recursive, &openings, &shortest_paths);
                    (*label, paths)
                })
                .collect();
        }
        let pair = DirectionPair {
            ingress: Direction::West,
            egress: Direction::East,
        };
        shortest_paths[&b'T'][&pair]
    }

    fn part_2(_input: Self::Input) -> Self::Output2 {
        MerryChristmas
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Room {
    recursive: Grid<u8>,
    mundane: Grid<u8>,
}

impl Room {
    fn new(recursive: Grid<u8>, mundane: Grid<u8>) -> Self {
        Self { recursive, mundane }
    }
}

fn solve_mundane(grid: &Grid<u8>, openings: &HashMap<Direction, Position>) -> ShortestPaths {
    let mut shortest_paths = HashMap::new();
    for ingress in DIRS {
        for egress in DIRS {
            if ingress == egress {
                continue;
            }
            let start = openings[&ingress];
            let end = openings[&egress];
            if let Some(distance) = bfs(start, end, grid) {
                let pair = DirectionPair { ingress, egress };
                shortest_paths.insert(pair, distance);
            }
        }
    }
    shortest_paths
}

fn solve_recursive(
    room: &Grid<u8>,
    openings: &HashMap<Direction, Position>,
    shortest_paths: &HashMap<u8, ShortestPaths>,
) -> ShortestPaths {
    let mut output = HashMap::new();
    for ingress in DIRS {
        dijkstra_distances(ingress, room, openings, shortest_paths, &mut output);
    }
    output
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct DirectionPair {
    ingress: Direction,
    egress: Direction,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct RecursiveNode {
    position: Position,
    side: Direction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn opposite(&self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

fn find_openings(grid: &Grid<u8>) -> [Position; 4] {
    let n = grid.n_rows();
    let m = grid.n_cols();
    let north = grid.rows[0]
        .iter()
        .enumerate()
        .find_map(|(j, c)| if c != &WALL { Some((0, j)) } else { None })
        .unwrap();
    let south = grid.rows[n - 1]
        .iter()
        .enumerate()
        .find_map(|(j, c)| if c != &WALL { Some((n - 1, j)) } else { None })
        .unwrap();
    let west = (0..n)
        .find_map(|i| {
            if grid[(i, 0)] != WALL {
                Some((i, 0))
            } else {
                None
            }
        })
        .unwrap();
    let east = (0..n)
        .find_map(|i| {
            if grid[(i, m - 1)] != WALL {
                Some((i, m - 1))
            } else {
                None
            }
        })
        .unwrap();
    [north, east, south, west]
}

fn bfs(start: Position, end: Position, grid: &Grid<u8>) -> Option<u64> {
    let nc = grid.neighbor_context();
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    while let Some((position, distance)) = queue.pop_front() {
        if position == end {
            return Some(distance);
        }
        if visited.contains(&position) {
            continue;
        }
        visited.insert(position);
        for x in nc.cardinal_neighbors_of(position) {
            if !visited.contains(&x) && grid[x] != WALL {
                queue.push_back((x, distance + 1));
            }
        }
    }
    None
}

fn dijkstra_distances(
    ingress: Direction,
    room: &Grid<u8>,
    openings: &HashMap<Direction, Position>,
    shortest_paths: &HashMap<u8, ShortestPaths>,
    output: &mut ShortestPaths,
) {
    let start = RecursiveNode {
        position: openings[&ingress],
        side: ingress,
    };
    let weights = |node1: &RecursiveNode, node2: &RecursiveNode| -> u64 {
        let src_room = room[node1.position];
        let paths = &shortest_paths[&src_room];
        let pair = DirectionPair {
            ingress: node1.side,
            egress: node2.side.opposite(),
        };
        // 1 extra step to actually enter the destination room
        paths[&pair] + 1
    };
    let neighbors = |node: &RecursiveNode| -> _ {
        let nc = room.neighbor_context();
        let x = node.position;
        let src_room = &room[x];
        let paths = &shortest_paths[src_room];
        let src_side = node.side;
        DIRS.into_iter()
            .zip(DELTAS)
            .filter_map(move |(dst_side, dx)| {
                let pair = DirectionPair {
                    ingress: src_side,
                    egress: dst_side,
                };
                if paths.contains_key(&pair) {
                    let y = nc.checked_add(x, dx)?;
                    Some(RecursiveNode {
                        position: y,
                        side: dst_side.opposite(),
                    })
                } else {
                    None
                }
            })
    };
    let (distances, _) = dijkstra_shortest_path(start, weights, neighbors);
    for egress in DIRS {
        if egress == ingress {
            continue;
        }
        let end = openings[&egress];
        for (node, distance) in &distances {
            if node.position != end {
                continue;
            }
            let extra = if node.side == egress {
                0
            } else {
                let src_room = &room[end];
                let paths = &shortest_paths[src_room];
                let pair = DirectionPair {
                    ingress: node.side,
                    egress,
                };
                let Some(extra) = paths.get(&pair) else {
                    continue;
                };
                *extra
            };
            let pair = DirectionPair { ingress, egress };
            output.insert(pair, distance + extra);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = include_str!("res/day12_example.txt");

    #[test]
    fn test_part1() {
        let input = Day12::parse_input(EXAMPLE_INPUT);
        let output = Day12::part_1(input);
        assert_eq!(output, 19472200);
    }

    #[test]
    fn test_part2() {
        let input = Day12::parse_input(EXAMPLE_INPUT);
        let output = Day12::part_2(input);
        assert_eq!(output, MerryChristmas);
    }
}
