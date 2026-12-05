use std::{
    collections::{HashSet, VecDeque},
    fs,
    ops::Div,
    time::Instant,
};

use lib::{debugln, iter::Permutations};

type ParsedInput = Vec<Operation>;
type Output = u32;

#[derive(Debug, Copy, Clone)]
enum Operation {
    Noop,
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u8, u8),
    Octal,
    Bksp,
}

struct Microwave {
    current: u32,
}

impl Microwave {
    fn new() -> Microwave {
        Self { current: 0 }
    }

    fn with(current: u32) -> Microwave {
        Self { current }
    }

    fn current(&self) -> u32 {
        self.current
    }

    fn apply(&mut self, op: Operation) -> &Self {
        let next = match op {
            Operation::Append(n) => self.current * 10 + n,
            Operation::Multiply(n) => self.current * n,
            Operation::Divide(n) => self.current / n,
            Operation::Replace(a, b) => Microwave::replace(self.current, a, b),
            Operation::Octal => format!("{:o}", self.current).parse().unwrap(),
            Operation::Bksp => self.current / 10,
            _ => self.current,
        };

        if next <= 9999 {
            self.current = next;
        }

        self
    }

    fn apply_multiple(&mut self, ops: &[Operation]) -> &Self {
        for op in ops {
            self.apply(*op);
        }

        self
    }

    fn replace(current: u32, a: u8, b: u8) -> u32 {
        let str_repr = current.to_string();
        str_repr
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap()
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
    let input = fs::read_to_string("inputs/day-05.txt").unwrap();
    parse_input(&input.trim())
}

fn parse_input(input: &str) -> ParsedInput {
    input
        .split(' ')
        .map(|t| t.trim_matches(['[', ']']))
        .map(|t| {
            if let Some(n_str) = t.strip_prefix("*") {
                Operation::Multiply(n_str.parse().unwrap())
            } else if let Some(n_str) = t.strip_prefix("/") {
                Operation::Divide(n_str.parse().unwrap())
            } else if let Some((a, b)) = t.split_once("->") {
                Operation::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else if t == "oct" {
                Operation::Octal
            } else if t == "bksp" {
                Operation::Bksp
            } else {
                Operation::Append(t.parse().unwrap())
            }
        })
        .collect()
}

fn part1(input: &ParsedInput) -> Output {
    let mut input: ParsedInput = input.to_vec();
    input.push(Operation::Noop);

    debugln!("{:?}", input);
    let mut results: HashSet<u32> = HashSet::new();

    for ops in input.clone().permutations(3) {
        debugln!("{:?}", ops);
        let mut m = Microwave::new();
        results.insert(m.apply_multiple(&ops).current());
    }

    results.iter().sum()
}

fn part2(input: &ParsedInput) -> Output {
    let mut known: HashSet<u32> = HashSet::new();
    let mut remaining: VecDeque<u32> = VecDeque::new();

    remaining.push_back(0);

    while let Some(start_n) = remaining.pop_front() {
        for op in input {
            let result = Microwave::with(start_n).apply(*op).current();

            debugln!("* {} -> {:?} = {}", start_n, op, result);

            if !known.contains(&result) {
                remaining.push_back(result);
                known.insert(result);
                debugln!("+ {}", result);
            }
        }
    }

    known.iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::Operation::*;

    use super::*;

    #[test]
    fn test_microwave_operations() {
        let mut m = Microwave::new();

        assert_eq!(m.current(), 0);
        assert_eq!(m.apply(Append(3)).current(), 3);
        assert_eq!(m.apply(Multiply(100)).current(), 300);
        assert_eq!(m.apply(Divide(2)).current(), 150);
        assert_eq!(m.apply(Replace(0, 9)).current(), 159);
        assert_eq!(m.apply(Octal).current(), 237);
        assert_eq!(m.apply(Bksp).current(), 23);
    }

    fn input() -> ParsedInput {
        parse_input("[9] [*9] [/2] [1->9] [oct] [bksp]")
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input()), 35332647);
    }
}
