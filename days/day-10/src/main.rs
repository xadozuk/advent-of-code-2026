use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    fmt, fs,
    time::Instant,
};

use lib::{debug, debugln, grid::Grid, point::Point2d};

use crate::Tile::{Crystal, Path, Shelter};

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Tile {
    Path,
    Crystal,
    Shelter,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Path => '.',
            Crystal => '#',
            Shelter => 'S',
        };

        write!(f, "{}", c)
    }
}

#[derive(Debug)]
struct Region {
    grid: Grid<Tile>,
    robots: Vec<Point2d<i128>>,
    shelters: Vec<Point2d<i128>>,
}

type ParsedInput = Vec<Region>;
type Output = u128;
type Dist = u128;

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-10.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    let mut regions = vec![];

    for r in input.split("\n\n") {
        let mut robots = vec![];
        let mut shelters = vec![];
        let mut grid = vec![];

        for (i, line) in r.lines().enumerate() {
            let mut l = vec![];

            for (j, c) in line.chars().enumerate() {
                let tile = match c {
                    '#' => Tile::Crystal,
                    '.' => Tile::Path,
                    'S' => {
                        shelters.push((i as i128, j as i128).into());
                        Tile::Shelter
                    }
                    '@' => {
                        robots.push((i as i128, j as i128).into());
                        Tile::Path
                    }
                    _ => panic!("malformed input"),
                };

                l.push(tile);
            }

            grid.push(l);
        }

        regions.push(Region {
            grid: grid.into(),
            robots,
            shelters,
        });
    }

    regions
}

fn valid_neighboors(region: &Region, coord: &Point2d<i128>) -> Vec<(Point2d<i128>, Tile)> {
    let neighboors_coords = &[
        *coord + (-1, 0).into(),
        *coord + (0, 1).into(),
        *coord + (1, 0).into(),
        *coord + (0, -1).into(),
    ];

    neighboors_coords
        .iter()
        .map(|c| (*c, region.grid.at(c.x, c.y)))
        .filter(|(_, t)| t.is_some() && [Tile::Path, Tile::Shelter].contains(&t.unwrap()))
        .map(|(c, t)| (c, t.unwrap()))
        .collect()
}

fn walk_to_nearest_shelter(region: &Region, start: &Point2d<i128>) -> Option<Output> {
    debugln!("{}", region.grid);

    let mut queue: BinaryHeap<(Dist, Point2d<i128>)> = BinaryHeap::new();
    let mut visited: HashSet<Point2d<i128>> = HashSet::new();
    let mut distances: HashMap<Point2d<i128>, Dist> = HashMap::new();

    queue.push((0, *start));

    while let Some((dist, coord)) = queue.pop() {
        // debugln!(
        //     "visiting {:?} -> {:?}, ({})",
        //     coord,
        //     region.grid.at(coord.x, coord.y),
        //     dist
        // );

        if visited.contains(&coord) {
            // debugln!("{:?} already visited", coord);
            continue;
        }

        visited.insert(coord);

        // debugln!("valid neighboors: {:?}", valid_neighboors(region, &coord));

        for (n_coord, _) in valid_neighboors(region, &coord) {
            let n_dist = *distances.get(&n_coord).unwrap_or(&Dist::MAX);
            let new_n_dist = dist.saturating_add(1);

            if new_n_dist <= n_dist {
                // debugln!("shortest distance for {:?} ({})", n_coord, new_n_dist);
                *distances.entry(n_coord).or_insert(Dist::MAX) = new_n_dist;

                queue.push((new_n_dist, n_coord));
            }
        }
    }

    debugln!("done walking the graph");

    // TODO: Check that we visited a shelter
    let mut paths: Vec<(Point2d<i128>, Dist)> = region
        .shelters
        .iter()
        .filter(|s| visited.contains(s))
        .map(|s| (*s, *distances.get(s).unwrap()))
        .collect();

    debugln!("found paths: {:?}", paths);

    if !paths.is_empty() {
        paths.sort_by_key(|p| p.1);
        debugln!("shortest shelter path: {:?}", paths[0]);
        Some(paths[0].1)
    } else {
        None
    }
}

fn walk_to_shelters(region: &Region) -> Vec<Output> {
    debugln!("robots: {:?}", region.robots);
    debugln!("shelters: {:?}", region.shelters);

    let path_lengths = region
        .robots
        .iter()
        .map(|r| walk_to_nearest_shelter(region, r).unwrap())
        .collect();

    debugln!("path lengths: {:?}", path_lengths);

    path_lengths
}

fn valid_moves(region: &Region, coords: &[Point2d<i128>]) -> Vec<Vec<Point2d<i128>>> {
    let mut result = vec![];

    let all_moves: &[Point2d<i128>] =
        &[(-1, 0).into(), (0, 1).into(), (1, 0).into(), (0, -1).into()];

    for m in all_moves {
        let new_coords: Vec<Point2d<i128>> = coords
            .iter()
            .map(|c| {
                let n_c = *c + *m;

                if region
                    .grid
                    .at(n_c.x, n_c.y)
                    .is_some_and(|t| [Tile::Path, Tile::Shelter].contains(&t))
                {
                    n_c
                } else {
                    *c
                }
            })
            .collect();

        if coords != new_coords {
            result.push(new_coords);
        }
    }

    result
}

fn d_coords(coords: &[Point2d<i128>]) -> Vec<(i128, i128)> {
    coords
        .iter()
        .map(|p| (p.x, p.y))
        .collect::<Vec<(i128, i128)>>()
}

fn d_region(region: &Region, coords: &[Point2d<i128>]) {
    for i in 0..region.grid.height() {
        for j in 0..region.grid.width() {
            if coords.contains(&(i as i128, j as i128).into()) {
                debug!("x");
            } else {
                debug!("{}", region.grid.at(i as i128, j as i128).unwrap());
            }
        }

        debugln!();
    }
}

fn compute_shelter_distances(region: &Region) -> HashMap<Point2d<i128>, Dist> {
    let mut distances = HashMap::new();

    for shelter in &region.shelters {
        let mut queue: BinaryHeap<(Dist, Point2d<i128>)> = BinaryHeap::new();
        let mut visited: HashSet<Point2d<i128>> = HashSet::new();

        queue.push((0, *shelter));

        while let Some((dist, coord)) = queue.pop() {
            // debugln!(
            //     "visiting {:?} -> {:?}, ({})",
            //     coord,
            //     region.grid.at(coord.x, coord.y),
            //     dist
            // );

            if visited.contains(&coord) {
                // debugln!("{:?} already visited", coord);
                continue;
            }

            visited.insert(coord);

            // debugln!("valid neighboors: {:?}", valid_neighboors(region, &coord));

            for (n_coord, _) in valid_neighboors(region, &coord) {
                let n_dist = *distances.get(&n_coord).unwrap_or(&Dist::MAX);
                let new_n_dist = dist.saturating_add(1);

                if new_n_dist <= n_dist {
                    // debugln!("shortest distance for {:?} ({})", n_coord, new_n_dist);
                    *distances.entry(n_coord).or_insert(Dist::MAX) = new_n_dist;

                    queue.push((new_n_dist, n_coord));
                }
            }
        }

        debugln!("done walking the graph");
    }

    distances
}

fn heuristic(coords: &[Point2d<i128>], distances: &HashMap<Point2d<i128>, Dist>) -> Dist {
    coords.iter().map(|c| distances[c]).max().unwrap()
}

fn walk_to_nearest_shelter_parallel(region: &Region) -> Option<Output> {
    let distances = compute_shelter_distances(region);

    debugln!("Before A*");
    d_region(region, &region.robots);

    // A*
    let mut open = BinaryHeap::new();
    let mut bests = HashMap::new();

    debugln!("Start A*, {:?}", d_coords(&region.robots));

    open.push((Reverse(0), 0, region.robots.clone()));

    while let Some((Reverse(f), g, coords)) = open.pop() {
        debugln!("visiting: {:?} -> {} ({})", d_coords(&coords), g, f);
        d_region(region, &coords);

        if g >= *bests.get(&coords).unwrap_or(&Dist::MAX) {
            debugln!("already know a shortest path");
            continue;
        }

        if coords == region.shelters {
            println!("Arrived at shelters in {}", g);
            return Some(g);
        }

        bests.insert(coords.clone(), g);

        let new_g = g.saturating_add(1);

        for n_coords in valid_moves(region, &coords) {
            let new_h = heuristic(&n_coords, &distances);
            debugln!("valid move: {:?} -> {} + {}", d_coords(&n_coords), g, new_h);

            if g < *bests.get(&n_coords).unwrap_or(&Dist::MAX) {
                open.push((Reverse(new_g + new_h), new_g, n_coords));
            }
        }
    }

    None
}

fn part1(input: &ParsedInput) -> Output {
    input
        .iter()
        .map(|r| walk_to_shelters(r).iter().sum::<Output>())
        .product()
}

fn part2(input: &ParsedInput) -> Output {
    input
        .iter()
        .map(|r| walk_to_nearest_shelter_parallel(r).unwrap())
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
        "#
            .trim(),
        )
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 48384);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input()), 21 * 16 * 34);
    }
}
