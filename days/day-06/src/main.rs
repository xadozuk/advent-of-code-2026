use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet, VecDeque},
    fs,
    time::Instant,
};

use lib::{debug, debugln};

type ConnectionId = u32;
type ParsedInput = HashMap<ConnectionId, HashSet<ConnectionId>>;
type Output = u32;

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!(
        "Result (part 2): {} [{:?}]",
        part2(&input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026),
        start.elapsed()
    );
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-06.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input
        .lines()
        .map(|line| {
            let (start, connected_to) = line.split_once('-').unwrap();
            let endpoints = connected_to
                .split(',')
                .map(|e| e.parse().unwrap())
                .collect();

            (start.parse().unwrap(), endpoints)
        })
        .collect()
}

fn full_mesh(input: &ParsedInput) -> ParsedInput {
    let mut full_mesh: ParsedInput = HashMap::new();

    for (start, endpoints) in input {
        for endpoint in endpoints {
            full_mesh.entry(*start).or_default().insert(*endpoint);
            full_mesh.entry(*endpoint).or_default().insert(*start);
        }
    }

    full_mesh
}

fn display_grid(grid: &[Vec<ConnectionId>]) {
    debugln!("---");
    let max_digits = (grid.len().pow(2)).to_string().len();

    for (i, line) in grid.iter().enumerate() {
        debugln!(
            "{}",
            line.iter()
                .map(|n| format!("{:0>width$}", n.to_string(), width = max_digits))
                .collect::<Vec<String>>()
                .join("--")
        );

        if i < grid.len() - 1 {
            debugln!(
                "{}",
                vec!["|"; line.len()].join(&" ".repeat(max_digits + 1))
            );
        }
    }

    debugln!("---");
}

fn is_grid_full(grid: &[Vec<ConnectionId>]) -> bool {
    grid.iter().all(|line| line.iter().all(|c| *c != 0))
}

fn neighboors(grid: &[Vec<ConnectionId>], coords: (usize, usize)) -> (Vec<ConnectionId>, usize) {
    let mut neighboors = vec![];
    let mut unknown = 0;

    if coords.0 > 0 {
        if grid[coords.0 - 1][coords.1] != 0 {
            neighboors.push(grid[coords.0 - 1][coords.1]);
        } else {
            unknown += 1;
        }
    }

    if coords.0 < grid.len() - 1 {
        if grid[coords.0 + 1][coords.1] != 0 {
            neighboors.push(grid[coords.0 + 1][coords.1]);
        } else {
            unknown += 1;
        }
    }

    if coords.1 > 0 {
        if grid[coords.0][coords.1 - 1] != 0 {
            neighboors.push(grid[coords.0][coords.1 - 1])
        } else {
            unknown += 1;
        }
    }

    if coords.1 < grid[0].len() - 1 {
        if grid[coords.0][coords.1 + 1] != 0 {
            neighboors.push(grid[coords.0][coords.1 + 1])
        } else {
            unknown += 1
        }
    }

    (neighboors, unknown)
}

fn find_best_candidate(grid: &[Vec<ConnectionId>]) -> ((usize, usize), Vec<ConnectionId>, usize) {
    let mut result: Vec<((usize, usize), Vec<ConnectionId>, usize)> = Vec::new();
    for (i, line) in grid.iter().enumerate() {
        for (j, cell) in line.iter().enumerate() {
            if *cell != 0 {
                continue;
            }

            let (neighboors, unknown) = neighboors(grid, (i, j));

            result.push(((i, j), neighboors, unknown));
        }
    }

    result.sort_by_key(|(_, n, u)| (Reverse(n.len()), *u));
    result.first().unwrap().clone()
}

fn fill_grid(input: &ParsedInput) -> Vec<Vec<ConnectionId>> {
    let full_mesh = full_mesh(input);

    debugln!("{:?}", full_mesh);

    let size = full_mesh.len().isqrt();
    let mut grid: Vec<Vec<ConnectionId>> = vec![vec![0; size]; size];
    let mut remaining: HashSet<ConnectionId> = full_mesh.keys().copied().collect();

    let first = full_mesh.iter().find(|(_, conn)| conn.len() == 2).unwrap();

    //Place the first connection in a corner
    grid[0][0] = *first.0;
    let mut conns = first.1.iter();
    grid[0][1] = *conns.next().unwrap();
    grid[1][0] = *conns.next().unwrap();

    remaining.remove(&grid[0][0]);
    remaining.remove(&grid[0][1]);
    remaining.remove(&grid[1][0]);

    while !is_grid_full(&grid) {
        // display_grid(&grid);

        let (coords, neighboors, _) = find_best_candidate(&grid);

        debugln!("* remaining: {:?}", remaining);
        debugln!("* best candidate: {:?}", (&coords, &neighboors));

        let id = full_mesh
            .iter()
            .find(|(id, conns)| {
                remaining.contains(id) && neighboors.iter().all(|n| conns.contains(n))
            })
            .unwrap();

        debugln!("* found matching id: {:?}", id);

        remaining.remove(id.0);
        grid[coords.0][coords.1] = *id.0;
    }

    debugln!("END");
    display_grid(&grid);

    grid
}

fn part1(input: &ParsedInput) -> Output {
    let grid = fill_grid(input);
    let middle = grid.len() / 2;

    grid[middle][middle]
}

fn all_eq<T: Eq>(slice: &[T]) -> bool {
    slice.windows(2).all(|w| w[0] == w[1])
}

type Coord = (i32, i32);
type TransformFn = Box<dyn Fn(&Coord) -> Coord>;

fn part2(input: &ParsedInput, coords: [(ConnectionId, Coord); 3], target: ConnectionId) -> Output {
    let grid = fill_grid(input);
    let mut known_coords: HashMap<ConnectionId, Coord> = HashMap::new();
    let mut target_coords: Option<Coord> = None;

    let middle: i32 = (grid.len() / 2).try_into().unwrap();

    for (i, line) in grid.iter().enumerate() {
        for (j, cell) in line.iter().enumerate() {
            if coords.iter().find(|(id, _)| *cell == *id).is_some() {
                known_coords.insert(
                    *cell,
                    (i32::try_from(i).unwrap(), i32::try_from(j).unwrap()),
                );
            }

            if *cell == target {
                target_coords = Some((i32::try_from(i).unwrap(), i32::try_from(j).unwrap()));
            }
        }
    }

    let target_coords = target_coords.unwrap();

    debugln!(
        "* middle: ({}, {}) -> {}",
        middle,
        middle,
        grid[middle as usize][middle as usize]
    );
    debugln!("* target coords: {:?}", target_coords);
    debugln!("* known coords: {:?}", known_coords);

    let transforms: Vec<(&str, TransformFn)> = vec![
        ("translation", Box::new(|a: &Coord| (a.0, a.1))),
        ("rotate 90 clock", Box::new(|a: &Coord| (a.1, -a.0))),
        ("rotate 90 counterclock", Box::new(|a: &Coord| (-a.1, a.0))),
        ("rotate 180", Box::new(|a: &Coord| (-a.0, -a.1))),
        ("vertical sym", Box::new(|a: &Coord| (a.0, -a.1))),
        ("horizontal sym", Box::new(|a: &Coord| (-a.0, a.1))),
        ("diag \\ sym", Box::new(|a: &Coord| (a.1, a.0))),
        ("diag / sym", Box::new(|a: &Coord| (-a.1, -a.0))),
    ];

    let correct_transform = transforms
        .iter()
        .find(|(desc, t)| {
            let deltas: Vec<(i32, i32)> = coords
                .iter()
                .map(|(id, coords)| {
                    let transform_coords =
                        t(&(known_coords[id].0 - middle, known_coords[id].1 - middle));

                    (coords.0 - transform_coords.0, coords.1 - transform_coords.1)
                })
                .collect();

            debugln!("* {} delta: {:?}", desc, deltas);

            all_eq(&deltas)
        })
        .unwrap();

    debugln!("! found transform: {}", correct_transform.0);

    let (anchor_id, anchor_coords) = coords[0];
    let t_known_coords = correct_transform.1(&known_coords[&anchor_id]);

    let d = (
        anchor_coords.0 - t_known_coords.0,
        anchor_coords.1 - t_known_coords.1,
    );

    debugln!("* vector in new space: {:?}", d);

    let t_target_coords = correct_transform.1(&target_coords);

    debugln!("* transformed target coord: {:?}", t_target_coords);

    let scaled_target_coords = (t_target_coords.0 + d.0, t_target_coords.1 + d.1);

    debugln!("! target in new space: {:?}", scaled_target_coords);

    (scaled_target_coords.0.to_string() + &scaled_target_coords.1.to_string())
        .parse()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#
            .trim(),
        )
    }
    fn input2() -> ParsedInput {
        parse_input(
            r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
10-2,11
11-5,10,12
12-7,13
13-12,14
14-7,15
15-8,16
16-3,15
17-10,18
18-11,17,19
19-12,18,20
20-13,21,19
21-20,22
22-21,13,23
23-14,24,22
24-25,15,23
25-16
"#
            .trim(),
        )
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(&input(), [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
            1222
        );

        assert_eq!(
            part2(&input2(), [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
            1222
        );
    }
}
