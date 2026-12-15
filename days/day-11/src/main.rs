use std::{collections::HashSet, fs, time::Instant};

use lib::debugln;

use crate::{
    Condition::{GreaterThan, LessThan},
    Instruction::{AccPlus, MinusAcc},
};

#[derive(Debug, Copy, Clone)]
enum Condition {
    LessThan(i128),
    GreaterThan(i128),
}

#[derive(Debug, Copy, Clone)]
enum Instruction {
    AccPlus(i128, Option<Condition>),
    MinusAcc(i128, Option<Condition>),
}

type ParsedInput = Vec<Instruction>;
type Output = i128;

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-11.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input
        .lines()
        .map(|line| {
            let line = line.trim_prefix("acc = ");

            let condition = if line.contains("if") {
                let (_, cond) = line.split_once(" if ").unwrap();
                let (_, value_str) = cond.split_once(['<', '>']).unwrap();

                let value = value_str.trim().parse().unwrap();

                if cond.contains("<") {
                    Some(LessThan(value))
                } else {
                    Some(GreaterThan(value))
                }
            } else {
                None
            };

            let parts: Vec<&str> = line.split(" ").collect();

            // acc + X
            if line.starts_with("acc") {
                AccPlus(parts[2].parse().unwrap(), condition)
            }
            // X - acc
            else {
                MinusAcc(parts[0].parse().unwrap(), condition)
            }
        })
        .collect()
}

fn run(ops: &ParsedInput, start: i128, start_op: usize) -> Output {
    let mut acc = start;

    for op in ops.iter().skip(start_op) {
        match op {
            AccPlus(value, cond) => {
                if let Some(LessThan(n)) = cond
                    && acc < *n
                {
                    acc += *value
                } else if let Some(GreaterThan(n)) = cond
                    && acc > *n
                {
                    acc += *value
                } else if cond.is_none() {
                    acc += *value
                }
            }
            MinusAcc(value, cond) => {
                if let Some(LessThan(n)) = cond
                    && acc < *n
                {
                    acc = *value - acc
                } else if let Some(GreaterThan(n)) = cond
                    && acc > *n
                {
                    acc = *value - acc
                } else if cond.is_none() {
                    acc = *value - acc
                }
            }
        }
    }

    acc
}

fn part1(input: &ParsedInput) -> Output {
    run(input, 2026, 0)
}

fn part2(input: &ParsedInput) -> Output {
    let rev_ops: Vec<Instruction> = input.iter().rev().copied().collect();
    let rev_ops_len = rev_ops.len();

    let mut values: HashSet<i128> = HashSet::new();

    // TODO: not optimized enough, need to store ranges
    values.insert(2026);

    for (i, op) in rev_ops.into_iter().enumerate() {
        debugln!(
            "Progress: {}/{}, values count: {}",
            i,
            rev_ops_len,
            values.len()
        );
        // debugln!("{:?}", values);

        match op {
            AccPlus(value, cond) => match cond {
                Some(GreaterThan(n)) => {
                    let direct_values: Vec<i128> = values.iter().map(|acc| acc - value).collect();
                    let not_matched_values: Vec<i128> =
                        values.iter().filter(|acc| **acc <= n).copied().collect();

                    values = direct_values
                        .into_iter()
                        .chain(not_matched_values)
                        .collect();
                }
                Some(LessThan(n)) => {
                    let direct_values: Vec<i128> = values.iter().map(|acc| acc - value).collect();
                    let not_matched_values: Vec<i128> =
                        values.iter().filter(|acc| **acc >= n).copied().collect();

                    values = direct_values
                        .into_iter()
                        .chain(not_matched_values)
                        .collect();
                }
                None => {
                    values = values.iter().map(|acc| acc - value).collect();
                }
            },

            MinusAcc(value, cond) => match cond {
                Some(GreaterThan(n)) => {
                    let direct_values: Vec<i128> = values.iter().map(|acc| value - acc).collect();
                    let not_matched_values: Vec<i128> =
                        values.iter().filter(|acc| **acc <= n).copied().collect();

                    values = direct_values
                        .into_iter()
                        .chain(not_matched_values)
                        .collect();
                }
                Some(LessThan(n)) => {
                    let direct_values: Vec<i128> = values.iter().map(|acc| value - acc).collect();
                    let not_matched_values: Vec<i128> =
                        values.iter().filter(|acc| **acc >= n).copied().collect();

                    values = direct_values
                        .into_iter()
                        .chain(not_matched_values)
                        .collect();
                }
                None => {
                    values = values.iter().map(|acc| value - acc).collect();
                }
            },
        }

        // prune early
        values = values
            .iter()
            .filter(|start| run(input, **start, rev_ops_len - i - 1) == 2026)
            .copied()
            .collect();
    }

    debugln!("Final values: {:?}", values);

    values.len().try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#
            .trim(),
        )
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 3545);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input()), 40);
    }
}
