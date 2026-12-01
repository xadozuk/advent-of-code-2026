use std::{cmp::Reverse, collections::HashMap, fs, time::Instant};

use lib::debug;

type ParsedInput = Vec<u32>;
type Output = u32;

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-01.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input.lines().map(|n| n.parse().unwrap()).collect()
}

fn part1(input: &ParsedInput) -> Output {
    let mut counts: Vec<(u32, usize)> = input
        .iter()
        .fold(HashMap::new(), |mut acc, v| {
            *acc.entry(*v).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect();

    counts.sort_by_key(|e| Reverse(e.1));

    counts.iter().take(3).map(|t| t.0).product()
}

fn part2(input: &ParsedInput) -> Output {
    let mut counts: Vec<(u32, usize)> = input
        .iter()
        .fold(HashMap::new(), |mut acc, v| {
            *acc.entry(*v).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect();

    counts.sort_by_key(|e| e.1);

    counts.iter().take(3).map(|t| t.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input()), 193050);
    }
}
