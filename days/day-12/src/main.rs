use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    fs,
    time::Instant,
};

use lib::{debugln, grid::Grid, iter::Permutations, point::Point2d};

use crate::Orientation::{Horizontal, Vertical};

type ParsedInput = HashMap<char, Room>;
type Output = u32;
type Dist = u128;
type Point = Point2d<i128>;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Tile {
    Wall,
    Empty,
}

#[derive(Hash, PartialEq, Eq, Copy, Clone, Debug)]
enum Direction {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Hash, PartialEq, Eq, Copy, Clone, Debug)]
enum Orientation {
    Horizontal,
    Vertical,
}

type DirectionPair = (Direction, Direction);

#[derive(Debug)]
struct Room {
    name: char,
    recursive: Grid<char>,
    mundane: Grid<Tile>,
}

impl Room {
    fn from(name: char, recursive: &str, mundane: &str) -> Self {
        let r = recursive
            .lines()
            .map(|l| l.chars().collect())
            .collect::<Vec<Vec<char>>>()
            .into();

        let m = mundane
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| match c {
                        '#' => Tile::Wall,
                        '.' => Tile::Empty,
                        _ => panic!("Malformed input"),
                    })
                    .collect()
            })
            .collect::<Vec<Vec<Tile>>>()
            .into();

        Self {
            name,
            recursive: r,
            mundane: m,
        }
    }
}

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-12.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input
        .split("\n\n\n")
        .map(|s| {
            let parts: Vec<&str> = s.split("\n\n").collect();
            let name = parts[0].split("\"").collect::<Vec<&str>>()[1];

            Room::from(name.chars().next().unwrap(), parts[1], parts[2])
        })
        .map(|r| (r.name, r))
        .collect()
}

fn get_border_hole_coords(
    grid: &Grid<Tile>,
    predicate: impl Fn(&(usize, usize, &Tile)) -> bool,
) -> Point {
    (*grid
        .iter_enumerate()
        .filter(predicate)
        .take(1)
        .map(|(i, j, _)| (i as i128, j as i128))
        .collect::<Vec<(i128, i128)>>()
        .first()
        .unwrap())
    .into()
}

fn valid_neighboors(grid: &Grid<Tile>, coord: &Point) -> Vec<(Point, Tile)> {
    let neighboors_coords = &[
        *coord + (-1, 0).into(),
        *coord + (0, 1).into(),
        *coord + (1, 0).into(),
        *coord + (0, -1).into(),
    ];

    neighboors_coords
        .iter()
        .map(|c| (*c, grid.at(c.x, c.y)))
        .filter(|(_, t)| t.is_some() && t.unwrap() == Tile::Empty)
        .map(|(c, t)| (c, t.unwrap()))
        .collect()
}

fn dijkstra(grid: &Grid<Tile>, start: &Point) -> HashMap<Point, Dist> {
    let mut queue: BinaryHeap<(Dist, Point)> = BinaryHeap::new();
    let mut visited: HashSet<Point> = HashSet::new();
    let mut distances: HashMap<Point, Dist> = HashMap::new();

    queue.push((0, *start));

    while let Some((dist, coord)) = queue.pop() {
        if visited.contains(&coord) {
            continue;
        }

        visited.insert(coord);

        for (n_coord, _) in valid_neighboors(grid, &coord) {
            let n_dist = *distances.get(&n_coord).unwrap_or(&Dist::MAX);
            let new_n_dist = dist.saturating_add(1);

            if new_n_dist <= n_dist {
                // debugln!("shortest distance for {:?} ({})", n_coord, new_n_dist);
                *distances.entry(n_coord).or_insert(Dist::MAX) = new_n_dist;

                queue.push((new_n_dist, n_coord));
            }
        }
    }

    distances
}

fn solve_mundane(room: &Room) -> HashMap<DirectionPair, Dist> {
    let mut results = HashMap::new();

    let left = get_border_hole_coords(&room.mundane, |(i, _, t)| *i == 0 && **t == Tile::Empty);
    let right = get_border_hole_coords(&room.mundane, |(i, _, t)| {
        *i == room.mundane.width() - 1 && **t == Tile::Empty
    });
    let top = get_border_hole_coords(&room.mundane, |(_, j, t)| *j == 0 && **t == Tile::Empty);
    let bottom = get_border_hole_coords(&room.mundane, |(_, j, t)| {
        *j == room.mundane.height() - 1 && **t == Tile::Empty
    });

    let pairs: HashMap<Direction, Point> = [
        (Direction::Left, left),
        (Direction::Right, right),
        (Direction::Top, top),
        (Direction::Bottom, bottom),
    ]
    .into();

    // TODO: Can be optimized to no re-compute reverse path
    for start in pairs.keys() {
        let paths = dijkstra(&room.mundane, &pairs[start]);

        for end in pairs.keys().filter(|d| *d != start) {
            if paths.contains_key(&pairs[end]) {
                results.insert((*start, *end), paths[&pairs[end]]);
            }
        }
    }

    results
}

type MundanePaths = HashMap<char, HashMap<DirectionPair, Dist>>;
type RecursePaths = HashMap<u32, HashMap<((char, char), Direction, Orientation, Direction), Dist>>;

fn hydrate(regions: &ParsedInput) -> (MundanePaths, RecursePaths) {
    let mut mundane_paths: MundanePaths = HashMap::new();
    let mut recurse_paths: RecursePaths = HashMap::new();

    // First path-find all mundane room
    for (name, room) in regions {
        mundane_paths.insert(*name, solve_mundane(room));
    }

    for p in &mundane_paths {
        debugln!("{:?}", p);
    }

    // Second compute all permutations for 1st level of recurse
    // So we can virtual expand after that

    let all_region_pairs = regions
        .keys()
        .copied()
        .collect::<Vec<char>>()
        .permutations(2);

    for pair in all_region_pairs {
        let (a, b) = (pair[0], pair[1]);

        // Horizontal
        for input in [Direction::Top, Direction::Left, Direction::Bottom] {
            for output in [Direction::Top, Direction::Right, Direction::Bottom] {
                if mundane_paths.contains_key(&a)
                    && mundane_paths.contains_key(&b)
                    && mundane_paths[&a].contains_key(&(input, Direction::Right))
                    && mundane_paths[&b].contains_key(&(Direction::Left, output))
                {
                    let dist = mundane_paths[&a][&(input, Direction::Right)]
                        + mundane_paths[&b][&(Direction::Left, output)];

                    recurse_paths
                        .entry(1)
                        .or_insert(HashMap::new())
                        .insert(((a, b), input, Horizontal, output), dist);
                    recurse_paths
                        .entry(1)
                        .or_insert(HashMap::new())
                        .insert(((b, a), output, Horizontal, input), dist);
                }
            }
        }

        // Vertical
        for input in [Direction::Left, Direction::Top, Direction::Right] {
            for output in [Direction::Left, Direction::Bottom, Direction::Right] {
                if mundane_paths.contains_key(&a)
                    && mundane_paths.contains_key(&b)
                    && mundane_paths[&a].contains_key(&(input, Direction::Bottom))
                    && mundane_paths[&b].contains_key(&(Direction::Top, output))
                {
                    let dist = mundane_paths[&a][&(input, Direction::Bottom)]
                        + mundane_paths[&b][&(Direction::Top, output)];

                    recurse_paths
                        .entry(1)
                        .or_insert(HashMap::new())
                        .insert(((a, b), input, Vertical, output), dist);
                    recurse_paths
                        .entry(1)
                        .or_insert(HashMap::new())
                        .insert(((b, a), output, Vertical, input), dist);
                }
            }
        }
    }

    for p in &recurse_paths {
        debugln!("{:?}", p);
    }

    (mundane_paths, recurse_paths)
}

fn solve(start: char, n_recurse: u32, regions: &ParsedInput) -> Output {
    let (mundane_paths, recurse_paths) = hydrate(regions);

    0
}

fn part1(input: &ParsedInput) -> Output {
    0
}

fn part2(input: &ParsedInput) -> Output {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
            "#
            .trim(),
        )
    }

    #[test]
    fn test_run() {
        let input = input();

        assert_eq!(solve('T', 1, &input), 40);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input()), 0);
    }
}
