use std::{cmp::Reverse, collections::HashMap, fs, ops::Index, sync::LazyLock, time::Instant};

use lib::{debug, debugln};

type ParsedInput = String;
type Output = usize;

static WAYPOINT_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

static WAYPOINT_MAPPING: LazyLock<HashMap<char, usize>> = LazyLock::new(|| {
    let mut h = HashMap::new();
    for (index, waypoint) in WAYPOINT_ORDER.iter().enumerate() {
        h.insert(*waypoint, index);
    }

    h
});

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-02.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input.trim().to_string()
}

fn distance(pos: &char, target: &char) -> usize {
    // debug!("pos: {}, target: {}", pos, target);
    let d = (WAYPOINT_ORDER.len() + WAYPOINT_MAPPING[target] - WAYPOINT_MAPPING[pos])
        % WAYPOINT_ORDER.len();
    // debugln!(" -> {}", d);

    if d == 0 { WAYPOINT_ORDER.len() } else { d }
}

fn current_waypoint(pos: usize) -> char {
    WAYPOINT_ORDER[pos % WAYPOINT_ORDER.len()]
}

fn part1(input: &str) -> Output {
    let mut pos = 0;
    let remaining = input.chars();

    for target in remaining {
        pos += distance(&current_waypoint(pos), &target);
    }

    pos
}

fn part2(input: &str) -> Output {
    let mut pos = 0;
    let mut remaining: HashMap<char, usize> = HashMap::new();

    input
        .chars()
        .for_each(|t| *remaining.entry(t).or_insert(0) += 1);

    while remaining.values().sum::<usize>() > 0 {
        let mut sorted_targets: Vec<&char> = remaining
            .iter()
            .filter(|(_, v)| **v > 0)
            .map(|(k, _)| k)
            .collect();

        sorted_targets.sort_by_key(|a| Reverse(distance(&current_waypoint(pos), a)));

        pos += distance(&current_waypoint(pos), sorted_targets[0]);

        remaining
            .entry(*sorted_targets[0])
            .and_modify(|e| *e = e.saturating_sub(1));
    }

    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = vec![("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

        for (value, expected) in input {
            assert_eq!(part1(value), expected);
        }
    }

    #[test]
    fn test_part2() {
        let input = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (value, expected) in input {
            assert_eq!(part2(value), expected);
        }
    }
}
