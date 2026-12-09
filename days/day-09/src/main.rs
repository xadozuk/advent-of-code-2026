use SolutionStatus::*;
use Tile::*;
use lib::{debugln, grid::Grid};
use std::{
    collections::{HashMap, HashSet},
    fmt, fs,
    thread::sleep,
    time::{Duration, Instant},
};

type ParsedInput = Grid<Tile>;
type Output = u128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerBR,
    CornerBL,
    CornerAR,
    CornerAL,
}

#[derive(PartialEq, Debug)]
enum SolutionStatus {
    Correct,
    InnerLoop,
    Incomplete,
    Wrong,
}

const CAN_LEFT: [Option<Tile>; 3] = [Some(Horizontal), Some(CornerAR), Some(CornerBR)];
const CAN_RIGHT: [Option<Tile>; 3] = [Some(Horizontal), Some(CornerAL), Some(CornerBL)];
const CAN_TOP: [Option<Tile>; 3] = [Some(Vertical), Some(CornerBR), Some(CornerBL)];
const CAN_BOTTOM: [Option<Tile>; 3] = [Some(Vertical), Some(CornerAL), Some(CornerAR)];

const NOT_LEFT: [Option<Tile>; 5] = [
    None,
    Some(Obstruction),
    Some(Vertical),
    Some(CornerAL),
    Some(CornerBL),
];
const NOT_RIGHT: [Option<Tile>; 5] = [
    None,
    Some(Obstruction),
    Some(Vertical),
    Some(CornerAR),
    Some(CornerBR),
];
const NOT_TOP: [Option<Tile>; 5] = [
    None,
    Some(Obstruction),
    Some(Horizontal),
    Some(CornerAR),
    Some(CornerAL),
];
const NOT_BOTTOM: [Option<Tile>; 5] = [
    None,
    Some(Obstruction),
    Some(Horizontal),
    Some(CornerBR),
    Some(CornerBL),
];

impl Tile {
    fn print_time(&self) -> u128 {
        match self {
            Vertical => 2,
            Horizontal => 3,
            CornerBR => 5,
            CornerBL => 7,
            CornerAR => 11,
            CornerAL => 13,
            _ => 0,
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Obstruction => '#',
            Damaged => '.',
            Vertical => '|',
            Horizontal => '-',
            CornerBR => 'F',
            CornerBL => '7',
            CornerAR => 'L',
            CornerAL => 'J',
        };

        write!(f, "{}", c)?;
        Ok(())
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
    let input = fs::read_to_string("inputs/day-09.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Obstruction,
                    '.' => Damaged,
                    '|' => Vertical,
                    '-' => Horizontal,
                    'F' => CornerBR,
                    '7' => CornerBL,
                    'L' => CornerAR,
                    'J' => CornerAL,
                    _ => {
                        panic!("malformed input")
                    }
                })
                .collect()
        })
        .collect::<Vec<Vec<Tile>>>()
        .into()
}

fn print_time(input: &ParsedInput) -> u128 {
    let mut total = 0;

    for (i, j, tile) in input.iter_enumerate() {
        total += tile.print_time() * (1 + i as u128 + 1000 * j as u128)
    }

    total
}

fn fill_grid(input: &ParsedInput) -> ParsedInput {
    let mut grid: Grid<Tile> = input.clone();

    debugln!("{}", grid);

    loop {
        let mut changed = false;

        for i in 0..grid.height() {
            for j in 0..grid.width() {
                let (i, j): (i128, i128) = (i as i128, j as i128);

                let left = grid.at(i, j - 1);
                let right = grid.at(i, j + 1);
                let top = grid.at(i - 1, j);
                let bottom = grid.at(i + 1, j);

                let tile = grid.at(i, j).unwrap();

                if tile == Obstruction {
                    continue;
                }

                // L
                if NOT_LEFT.contains(&left) && NOT_BOTTOM.contains(&bottom) && tile != CornerAR {
                    grid.set_at(i, j, CornerAR);
                    changed = true;
                }
                // J
                else if NOT_RIGHT.contains(&right)
                    && NOT_BOTTOM.contains(&bottom)
                    && tile != CornerAL
                {
                    grid.set_at(i, j, CornerAL);
                    changed = true;
                }
                // F
                else if NOT_LEFT.contains(&left) && NOT_TOP.contains(&top) && tile != CornerBR {
                    grid.set_at(i, j, CornerBR);
                    changed = true;
                }
                // 7
                else if NOT_RIGHT.contains(&right) && NOT_TOP.contains(&top) && tile != CornerBL {
                    grid.set_at(i, j, CornerBL);
                    changed = true;
                }
                // -
                else if CAN_LEFT.contains(&left)
                    && CAN_RIGHT.contains(&right)
                    && tile != Horizontal
                {
                    grid.set_at(i, j, Horizontal);
                    changed = true;
                }
                // |
                else if CAN_TOP.contains(&top) && CAN_BOTTOM.contains(&bottom) && tile != Vertical
                {
                    grid.set_at(i, j, Vertical);
                    changed = true;
                }
                // Direct conn
                else if CAN_LEFT.contains(&left)
                    && CAN_BOTTOM.contains(&bottom)
                    && tile != CornerBL
                {
                    grid.set_at(i, j, CornerBL);
                    changed = true;
                } else if CAN_RIGHT.contains(&right)
                    && CAN_BOTTOM.contains(&bottom)
                    && tile != CornerBR
                {
                    grid.set_at(i, j, CornerBR);
                    changed = true;
                } else if CAN_LEFT.contains(&left) && CAN_TOP.contains(&top) && tile != CornerAL {
                    grid.set_at(i, j, CornerAL);
                    changed = true;
                } else if CAN_RIGHT.contains(&right) && CAN_TOP.contains(&top) && tile != CornerAR {
                    grid.set_at(i, j, CornerAR);
                    changed = true;
                }
                // Forced
                else if tile != Horizontal
                    && NOT_TOP.contains(&top)
                    && NOT_BOTTOM.contains(&bottom)
                {
                    grid.set_at(i, j, Horizontal);
                    changed = true;
                } else if tile != Vertical && NOT_LEFT.contains(&left) && NOT_RIGHT.contains(&right)
                {
                    grid.set_at(i, j, Vertical);
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }

        debugln!("{}", grid);
    }

    grid
}

fn part1(input: &ParsedInput) -> Output {
    let grid = fill_grid(input);

    debugln!("{}", grid);

    print_time(&grid)
}

fn could_fit(grid: &ParsedInput, (i, j): (i128, i128), tile: Tile) -> bool {
    let left = grid.at(i, j - 1);
    let right = grid.at(i, j + 1);
    let top = grid.at(i - 1, j);
    let bottom = grid.at(i + 1, j);

    match tile {
        Vertical => {
            (CAN_TOP.contains(&top) || top == Some(Damaged))
                && (CAN_BOTTOM.contains(&bottom) || bottom == Some(Damaged))
                && (NOT_LEFT.contains(&left) || left == Some(Damaged))
                && (NOT_RIGHT.contains(&right) || right == Some(Damaged))
        }
        Horizontal => {
            (CAN_LEFT.contains(&left) || left == Some(Damaged))
                && (CAN_RIGHT.contains(&right) || right == Some(Damaged))
                && (NOT_TOP.contains(&top) || top == Some(Damaged))
                && (NOT_BOTTOM.contains(&bottom) || bottom == Some(Damaged))
        }
        CornerBR => {
            (CAN_BOTTOM.contains(&bottom) || bottom == Some(Damaged))
                && (CAN_RIGHT.contains(&right) || right == Some(Damaged))
                && (NOT_TOP.contains(&top) || top == Some(Damaged))
                && (NOT_LEFT.contains(&left) || left == Some(Damaged))
        }
        CornerBL => {
            (CAN_BOTTOM.contains(&bottom) || bottom == Some(Damaged))
                && (CAN_LEFT.contains(&left) || left == Some(Damaged))
                && (NOT_TOP.contains(&top) || top == Some(Damaged))
                && (NOT_RIGHT.contains(&right) || right == Some(Damaged))
        }
        CornerAR => {
            (CAN_TOP.contains(&top) || top == Some(Damaged))
                && (CAN_RIGHT.contains(&right) || right == Some(Damaged))
                && (NOT_LEFT.contains(&left) || left == Some(Damaged))
                && (NOT_BOTTOM.contains(&bottom) || bottom == Some(Damaged))
        }
        CornerAL => {
            (CAN_TOP.contains(&top) || top == Some(Damaged))
                && (CAN_LEFT.contains(&left) || left == Some(Damaged))
                && (NOT_BOTTOM.contains(&bottom) || bottom == Some(Damaged))
                && (NOT_RIGHT.contains(&right) || right == Some(Damaged))
        }
        _ => false,
    }
}

fn check_solution(grid: &ParsedInput, start: (i128, i128)) -> SolutionStatus {
    let mut visited: HashSet<(i128, i128)> = HashSet::new();
    visited.insert(start);

    let mut dir = match grid.at(start.0, start.1) {
        Some(Horizontal) => (0, 1),
        Some(Vertical) => (1, 0),
        Some(CornerAL) => (0, -1),
        Some(CornerAR) => (-1, 0),
        Some(CornerBL) => (1, 0),
        Some(CornerBR) => (0, 1),
        Some(Damaged) => return Incomplete,
        _ => return Wrong,
    };

    let mut curr = (start.0 + dir.0, start.1 + dir.1);

    loop {
        if visited.contains(&curr) {
            // If we passed by (0, 0) it means that it is not necessarily an inner loop
            // caused by the last tile added
            if visited.contains(&(0, 0)) {
                return Wrong;
            } else {
                return InnerLoop;
            }
        }

        visited.insert(curr);

        dir = match grid.at(curr.0, curr.1) {
            Some(Horizontal) => dir,
            Some(Vertical) => dir,
            Some(CornerAL) => (-dir.1, -dir.0),
            Some(CornerAR) => (dir.1, dir.0),
            Some(CornerBL) => (dir.1, dir.0),
            Some(CornerBR) => (-dir.1, -dir.0),
            Some(Damaged) => return Incomplete,
            _ => return Wrong,
        };

        curr = (curr.0 + dir.0, curr.1 + dir.1);

        if curr == start {
            break;
        }
    }

    if visited.len()
        == grid
            .iter()
            .filter(|t| ![Obstruction, Damaged].contains(t))
            .count()
    {
        return Correct;
    }

    Wrong
}

fn try_solve_grid(
    grid: ParsedInput,
    blacklist: &mut HashMap<(i128, i128), HashSet<Tile>>,
) -> Option<ParsedInput> {
    debugln!("> try_solve_grid");
    debugln!("{}", grid);

    if grid.iter().filter(|t| **t == Damaged).count() == 0 {
        debugln!("checking solution");
        debugln!("{}", grid);
        if let state = check_solution(&grid, (0, 0))
            && state == Correct
        {
            debugln!("found a solution");
            return Some(grid);
        } else {
            return None;
        }
    }

    for i in 0..grid.height() {
        for j in 0..grid.width() {
            let (i, j): (i128, i128) = (i as i128, j as i128);

            if grid.at(i, j).unwrap() != Damaged {
                continue;
            }

            for candidate in [Vertical, Horizontal, CornerAL, CornerAR, CornerBL, CornerBR] {
                if blacklist.entry((i, j)).or_default().contains(&candidate) {
                    debugln!("{} BLACKLISTED at {:?}", candidate, (i, j));
                    continue;
                }

                debugln!("trying {} at {:?}", candidate, (i, j));
                if could_fit(&grid, (i, j), candidate) {
                    debugln!("could fit {} at {:?}", candidate, (i, j));

                    let mut new_grid = grid.clone();
                    new_grid.set_at(i, j, candidate);

                    // early check
                    let early_status = check_solution(&new_grid, (i, j));
                    debugln!("early check: {:?}", early_status);
                    match early_status {
                        Incomplete | Correct => {
                            if let Some(solved_grid) = try_solve_grid(new_grid, blacklist) {
                                return Some(solved_grid);
                            }
                        }
                        InnerLoop => {
                            debugln!("blacklist {} at {:?}", candidate, (i, j));
                            blacklist.entry((i, j)).or_default().insert(candidate);
                        }
                        _ => {}
                    }

                    debugln!("X for {} at {:?} ({:?})", candidate, (i, j), early_status);
                }
            }

            return None;
        }
    }

    None
}

fn part2(input: &ParsedInput) -> Output {
    let grid = fill_grid(input);

    let solved_grid = try_solve_grid(grid, &mut HashMap::new());

    print_time(&solved_grid.unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
...#..
......
F...F.
L..7..
......
...#..
        "#
            .trim(),
        )
    }

    #[test]
    fn test_print_time() {
        let grid = r#"
F-7
|#|
L-J"#
            .trim();

        assert_eq!(print_time(&parse_input(grid)), 50104);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 290521);
    }

    #[test]
    fn test_part1_ex2() {
        let input = parse_input(
            r#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
        "#
            .trim(),
        );

        assert_eq!(part1(&input), 1853455);
    }

    #[test]
    fn test_part2_ex1() {
        assert_eq!(part2(&input()), 662985);
    }

    #[test]
    fn test_part2_ex2() {
        let input = parse_input(
            r#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
        "#
            .trim(),
        );

        assert_eq!(part2(&input), 2663193);
    }

    #[test]
    fn test_check_solution() {
        let g1 = parse_input(
            r#"
        F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
        "#
            .trim(),
        );

        let g2 = parse_input(
            r#"
        F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
        "#
            .trim(),
        );

        assert_eq!(check_solution(&g1, (0, 0)), Correct);
        assert_eq!(check_solution(&g2, (0, 0)), Correct);
    }
}
