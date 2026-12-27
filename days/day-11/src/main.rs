use std::{
    cmp::{max, min},
    collections::HashSet,
    fs,
    ops::{Range, Sub},
    time::Instant,
};

use lib::{debug, debugln};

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
        // debugln!("{:?}", op);
        // debug!("{}", acc);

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

        // debugln!(" -> {}", acc);
    }

    acc
}

fn part1(input: &ParsedInput) -> Output {
    run(input, 2026, 0)
}

fn part2(input: &ParsedInput) -> Output {
    let ranges = run_part2(input, input.len());

    ranges.into_iter().fold(0, |acc, r| acc + r.count()) as i128
}

fn merge_ranges(ranges: &[Range<i128>]) -> Vec<Range<i128>> {
    let mut ranges = ranges.to_vec();
    let mut new_ranges: Vec<Range<i128>> = vec![];

    ranges.sort_by_key(|r| r.start);

    for r in ranges {
        if r.is_empty() {
            continue;
        }

        let last = new_ranges.last_mut();

        if let Some(last) = last
            && r.start <= last.end
        {
            *last = last.start..max(r.end, last.end);
        } else {
            new_ranges.push(r.clone());
        }
    }

    new_ranges
}

fn run_part2(input: &ParsedInput, nb_op: usize) -> Vec<Range<i128>> {
    let rev_ops: Vec<Instruction> = input.iter().rev().copied().collect();
    let rev_ops_len = rev_ops.len();

    let mut values: Vec<Range<i128>> = vec![2026..2027];

    for (i, op) in rev_ops.into_iter().take(nb_op).enumerate() {
        println!(
            "Progress: {}/{}, values count: {}",
            i,
            rev_ops_len,
            values.len()
        );
        debugln!("{:?}", values);
        debugln!("{:?}", op);

        match op {
            // acc = acc + X
            AccPlus(value, cond) => match cond {
                Some(GreaterThan(n)) => {
                    values = values
                        .iter()
                        .flat_map(|range| {
                            let not_matching = range.start..min(n + 1, range.end);
                            let matching =
                                max(n + 1, range.start - value)..max(n + 1, range.end - value);

                            // debugln!("r: {:?}", range);
                            // debugln!("nm: {:?}, m: {:?}", not_matching, matching);

                            [not_matching, matching]
                        })
                        .filter(|r| !r.is_empty())
                        .collect();
                }
                Some(LessThan(n)) => {
                    values = values
                        .iter()
                        .flat_map(|range| {
                            let not_matching = max(n, range.start)..range.end;
                            let matching = min(n, range.start - value)..min(n, range.end - value);

                            // debugln!("r: {:?}", range);
                            // debugln!("nm: {:?}, m: {:?}", not_matching, matching);

                            [not_matching, matching]
                        })
                        .filter(|r| !r.is_empty())
                        .collect();
                }
                None => {
                    values = values
                        .iter()
                        .map(|acc| Range {
                            start: acc.start - value,
                            end: acc.end - value,
                        })
                        .collect();
                }
            },
            // acc = X - acc
            MinusAcc(value, cond) => match cond {
                Some(GreaterThan(n)) => {
                    values = values
                        .iter()
                        .flat_map(|range| {
                            let not_matching = range.start..min(n + 1, range.end);
                            let matching =
                                max(n, value - range.end) + 1..max(n, value - range.start) + 1;

                            // debugln!("r: {:?}", range);
                            // debugln!("nm: {:?}, m: {:?}", not_matching, matching);

                            [not_matching, matching]
                        })
                        .filter(|r| !r.is_empty())
                        .collect();
                }
                Some(LessThan(n)) => {
                    values = values
                        .iter()
                        .flat_map(|range| {
                            let not_matching = max(n, range.start)..range.end;
                            let matching =
                                min(n, value - range.end) + 1..min(n, value - range.start) + 1;

                            // debugln!("r: {:?}", range);
                            // debugln!("nm: {:?}, m: {:?}", not_matching, matching);

                            [not_matching, matching]
                        })
                        .filter(|r| !r.is_empty())
                        .collect();
                }
                None => {
                    values = values
                        .iter()
                        .map(|acc| Range {
                            start: value - acc.end + 1,
                            end: value - acc.start + 1,
                        })
                        .collect();
                }
            },
        }
        debugln!("before merge: {:?}", values);

        values = merge_ranges(&values);

        debugln!("after merge: {:?}", values);
    }

    println!("Before sort");

    values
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
        let input = input();
        assert_eq!(part2(&input), 40);
    }

    #[test]
    fn test_int_op1() {
        let input = input();

        for take in 1..input.len() {
            debugln!("===");
            let skip = input.len() - take;

            debugln!("take rev: {}, skip: {}", take, skip);

            input.iter().skip(skip).for_each(|op| debugln!("{:?}", op));
            debugln!("---");

            let good_values: Vec<i128> = (0..4000)
                .map(|n| {
                    let r = run(&input, n, skip);
                    // debugln!("{} -> {}", n, r);
                    (n, r)
                })
                .filter(|(_, r)| *r == 2026)
                .map(|(n, _)| n)
                .collect();

            let ranges = run_part2(&input, take);
            let mut values: Vec<i128> = ranges
                .into_iter()
                .flat_map(|r| r.collect::<Vec<i128>>())
                .collect();
            values.sort();

            debugln!("Act: {:?}", values);
            debugln!("Exp: {:?}", good_values);

            assert_eq!(values, good_values);
        }
    }
}
