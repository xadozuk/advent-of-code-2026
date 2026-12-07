use std::{
    collections::{HashMap, HashSet},
    fs,
    time::Instant,
};

use lib::{debugln, point::Point2d};
use z3::{Solver, ast::Real};

type ParsedInput = HashMap<String, Vec<Location>>;
type Output = Coord;
type Coord = Point2d<i64>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Location {
    Absolute(Coord),
    Relative(String, Coord),
    Between(String, String),
}

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-07.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    let mut map: HashMap<String, Vec<Location>> = HashMap::new();

    for line in input.lines() {
        let r = if let Some((id, pair_str)) = line.split_once(" is between ") {
            let pair = pair_str.split_once(" and ").unwrap();
            (
                id.to_owned(),
                Location::Between(pair.0.to_owned(), pair.1.to_owned()),
            )
        } else if let Some((id, coord)) = line.split_once(" is at ") {
            (
                id.to_owned(),
                Location::Absolute(Coord::try_from(coord).unwrap()),
            )
        } else {
            // Relative
            let (id, remaining) = line.split_once(" is ").unwrap();
            let (coord, target) = remaining.split_once(" from ").unwrap();

            (
                id.to_owned(),
                Location::Relative(target.to_owned(), Coord::try_from(coord).unwrap()),
            )
        };

        map.entry(r.0).or_default().push(r.1);
    }

    map
}

fn solve_coord(
    target: &str,
    locations: &ParsedInput,
    visited: &HashSet<String>,
    depth: usize,
) -> Option<Coord> {
    debugln!("{}|> solving for {}", " ".repeat(depth), target);

    if visited.contains(target) {
        debugln!("{}│ ! loop prevention", " ".repeat(depth));
        return None;
    }

    let mut visited = visited.clone();
    visited.insert(target.to_string());

    for loc in locations.get(target).unwrap_or(&vec![]) {
        debugln!("{}│ * trying {:?}", " ".repeat(depth), loc);

        let r = match loc {
            Location::Absolute(coord) => Some(*coord),
            Location::Relative(relative_target, coord) => {
                solve_coord(relative_target, locations, &visited, depth + 1).map(|rel| rel + *coord)
            }
            Location::Between(a, b) => {
                if let Some(coord_a) = solve_coord(a, locations, &visited, depth + 1) {
                    solve_coord(b, locations, &visited, depth + 1)
                        .map(|coord_b| (coord_a + coord_b) / 2)
                } else {
                    None
                }
            }
        };

        debugln!("{} └ {} -> {:?} ({:?})", " ".repeat(depth), target, r, loc);

        if r.is_some() {
            return r;
        }
    }

    None
}

fn part1(input: &ParsedInput) -> Output {
    debugln!("{:?}", input);

    solve_coord("SHOVEL", input, &HashSet::new(), 0).unwrap()
}

fn x(id: &str) -> String {
    format!("{}.x", id)
}

fn y(id: &str) -> String {
    format!("{}.y", id)
}

fn part2(input: &ParsedInput) -> Output {
    let solver = Solver::new();

    let mut consts: HashMap<String, Real> = HashMap::new();

    for (id, locs) in input {
        consts.entry(x(id)).or_insert(Real::fresh_const(&x(id)));
        consts.entry(y(id)).or_insert(Real::fresh_const(&y(id)));

        for loc in locs {
            match loc {
                Location::Absolute(coord) => {
                    solver.assert(consts[&x(id)].eq(Real::from_rational(coord.x, 1)));
                    solver.assert(consts[&y(id)].eq(Real::from_rational(coord.y, 1)));
                }
                Location::Relative(target, coord) => {
                    consts
                        .entry(x(target))
                        .or_insert(Real::fresh_const(&x(target)));
                    consts
                        .entry(y(target))
                        .or_insert(Real::fresh_const(&y(target)));

                    solver.assert(
                        consts[&x(id)].eq(&consts[&x(target)] + Real::from_rational(coord.x, 1)),
                    );
                    solver.assert(
                        consts[&y(id)].eq(&consts[&y(target)] + Real::from_rational(coord.y, 1)),
                    );
                }
                Location::Between(a, b) => {
                    consts.entry(x(a)).or_insert(Real::fresh_const(&x(a)));
                    consts.entry(y(a)).or_insert(Real::fresh_const(&y(a)));
                    consts.entry(x(b)).or_insert(Real::fresh_const(&x(b)));
                    consts.entry(y(b)).or_insert(Real::fresh_const(&y(b)));

                    solver.assert(
                        consts[&x(id)]
                            .eq((&consts[&x(a)] + &consts[&x(b)]) / Real::from_rational(2, 1)),
                    );
                    solver.assert(
                        consts[&y(id)]
                            .eq((&consts[&y(a)] + &consts[&y(b)]) / Real::from_rational(2, 1)),
                    );
                }
            }
        }
    }

    let solution = solver
        .solutions([&consts[&x("X")], &consts[&y("X")]], false)
        .take(1)
        .next()
        .unwrap();

    Coord::from(
        solution[0].as_rational().unwrap().0,
        solution[1].as_rational().unwrap().0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#
            .trim(),
        )
    }

    fn input2() -> ParsedInput {
        parse_input(
            r#"
A is at 100, 100
B is 50, 50 from C
C is between A and D
C is at 300,-300
E is 100, -100 from D
F is at 250,-250
G is between F and E
X is between G and C
"#
            .trim(),
        )
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), Coord::from(10185, 13797));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input2()), Coord::from(362, -412));
    }
}
