use std::{fs, time::Instant};

use lib::debugln;

use crate::Tile::Tree;

type ParsedInput = Forest;
type Output = u32;

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
enum Tile {
    Tree,
    Empty,
}

struct Forest {
    tiles: Vec<Vec<Tile>>,
}

impl Forest {
    fn at(&self, i: usize, j: usize) -> Tile {
        self.tiles[i][j]
    }

    fn try_at(&self, i: usize, j: usize) -> Option<Tile> {
        if i >= self.height() || j >= self.width() {
            None
        } else {
            Some(self.at(i, j))
        }
    }

    fn width(&self) -> usize {
        self.tiles[0].len()
    }

    fn height(&self) -> usize {
        self.tiles.len()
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
    let input = fs::read_to_string("inputs/day-03.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    let tiles = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Tile::Tree,
                    _ => Tile::Empty,
                })
                .collect()
        })
        .collect();

    Forest { tiles }
}

fn part1(input: &ParsedInput) -> Output {
    let height = input.height();
    let width = input.width();

    let mut squares = 0;

    for i in 0..height {
        for j in 0..width {
            if input.at(i, j) != Tile::Tree {
                continue;
            }

            debugln!("Found tree at {:?}", (i, j));

            if i < height - 1 && j < width - 1 {
                for d in 1..(height - i).min(width - j) {
                    if input.at(i + d, j) != Tile::Tree {
                        continue;
                    }

                    debugln!("* Searching for square of size: {}", d);

                    if input.at(i, j + d) == Tile::Tree && input.at(i + d, j + d) == Tile::Tree {
                        debugln!("* Found square at {:?} of size {}", (i, j), d);
                        squares += 1;
                    }
                }
            }
        }
    }

    debugln!("-> Found {} squares", squares);

    squares
}

fn part2(input: &ParsedInput) -> Output {
    let height = input.height();
    let width = input.width();

    let mut squares = 0;

    debugln!("---");

    for i in 0..height {
        for j in 0..width {
            if input.at(i, j) != Tile::Tree {
                continue;
            }

            debugln!("Found tree at {:?}", (i, j));

            for d_i in 0..(height - i) {
                for d_j in 1..(width - j) {
                    if (d_i == 0 && d_j == 0) || input.at(i + d_i, j + d_j) != Tile::Tree {
                        continue;
                    }

                    debugln!("* Searching for square with vector: {:?}", (d_i, d_j));

                    let c1 = (i, j);
                    let c2 = (i + d_i, j + d_j);
                    let c3 = (i + d_i + d_j, (j + d_j).wrapping_sub(d_i));
                    let c4 = (i + d_j, j.wrapping_sub(d_i));

                    debugln!("> {:?} {:?} {:?} {:?}", c1, c2, c3, c4);

                    // We don't care about wrapping because it will be out of bound
                    if input.try_at(c3.0, c3.1) == Some(Tile::Tree)
                        && input.try_at(c4.0, c4.1) == Some(Tile::Tree)
                    {
                        debugln!(
                            "! Found square at {:?} with vector {:?}",
                            (i, j),
                            (d_i, d_j)
                        );
                        squares += 1;
                    }
                }
            }
        }
    }

    debugln!("-> Found {} squares", squares);

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> Vec<(&'static str, u32)> {
        vec![
            (
                r#"
#...#
.....
.....
.....
#...#
"#
                .trim(),
                1,
            ),
            (
                r#"
.#..#
.....
.....
.#..#
.....
"#
                .trim(),
                1,
            ),
            (
                r#"
.....
.....
.##..
.##..
.....
"#
                .trim(),
                1,
            ),
            (
                r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#
                .trim(),
                1,
            ),
            (
                r#"
#..#
.##.
.##.
#..#
"#
                .trim(),
                2,
            ),
            (
                r#"
#...#
.....
..#.#
.....
#.#.#
"#
                .trim(),
                2,
            ),
            (
                r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#
                .trim(),
                2,
            ),
            (
                r#"
.##..
.##.#
.....
#.##.
..##.
"#
                .trim(),
                2,
            ),
            (
                r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#
                .trim(),
                5,
            ),
            (
                r#"
#####
#####
#####
#####
#####
"#
                .trim(),
                30,
            ),
        ]
    }

    #[test]
    fn test_part1() {
        let tests = input();

        for (map, expected) in tests {
            assert_eq!(part1(&parse_input(map)), expected);
        }
    }

    #[test]
    fn test_part2() {
        let tests = vec![
            (
                r#"
#...#
.....
.....
.....
#...#
"#
                .trim(),
                1,
            ),
            (
                r#"
.#...
....#
.....
#....
...#.
"#
                .trim(),
                1,
            ),
            (
                r#"
..#..
.....
#...#
.....
..#..
"#
                .trim(),
                1,
            ),
            (
                r#"
....#..
.......
#......
.......
......#
.......
..#....
"#
                .trim(),
                1,
            ),
            (
                r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#
                .trim(),
                6,
            ),
            (
                r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#
                .trim(),
                6,
            ),
            (
                r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#
                .trim(),
                5,
            ),
            (
                r#"
#######
#######
#######
#######
#######
#######
#######
"#
                .trim(),
                196,
            ),
        ];

        for (map, expected) in tests {
            assert_eq!(part2(&parse_input(map)), expected);
        }
    }
}
