use std::{collections::HashMap, fs, range::Range, time::Instant};

use lib::debugln;

type ParsedInput = PasswordGenerator;
type Output = String;

#[derive(Debug)]
struct PasswordGenerator {
    seed: String,
    start: usize,
    length: usize,
}

impl PasswordGenerator {
    fn required_size(&self) -> usize {
        self.start + self.length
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
    let input = fs::read_to_string("inputs/day-08.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    let mut lines = input.lines();

    let seed = lines.next().unwrap().trim_prefix("Seed: ").to_string();

    let start: usize = lines
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse()
        .unwrap();

    let length = lines
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse()
        .unwrap();

    PasswordGenerator {
        seed,
        start: start - 1, // Start at 0
        length,
    }
}

fn expand_password(params: &PasswordGenerator) -> String {
    let mut password = params.seed.clone();

    let mut step = 0;
    while password.len() < params.required_size() {
        password = password.clone() + &password[step..=step * 2].chars().rev().collect::<String>();

        step += 1;
    }

    password
}

fn part1(input: &ParsedInput) -> Output {
    debugln!("{:?}", input);

    let expanded_password = expand_password(input);
    let password = &expanded_password[input.start..input.start + input.length];

    password.to_string()
}

fn find_step(virtual_n: usize) -> (usize, usize, usize) {
    let mut total = 0;

    for step in 1..=virtual_n + 1 {
        total += step;

        if total > virtual_n {
            return (step, total - step, total);
        }
    }

    panic!("Not possible");
}

fn find_password_char(
    seed: &str,
    i: usize,
    steps_index: &mut HashMap<usize, (usize, usize, usize)>,
    cache: &mut HashMap<usize, char>,
) -> char {
    if cache.contains_key(&i) {
        return cache[&i];
    }

    debugln!("* finding at pos {}", i);

    if i < seed.len() {
        let c = seed[i..i + 1].chars().next().unwrap();
        debugln!("* in seed range: {}", c);
        return c;
    }

    let virtual_i = i - seed.len();

    // Check if we have memoized the range
    let (step, step_start, total) = *steps_index
        .entry(virtual_i)
        .or_insert_with(|| find_step(virtual_i));

    debugln!(
        "* pos: {}, virtual pos: {}, step: {:?} (start: {}, total: {})",
        i,
        virtual_i,
        step,
        step_start,
        total
    );

    let virtual_target_block_start_pos = total - step_start - 1;
    let offset = step - (virtual_i - step_start + 1);
    let target_pos = virtual_target_block_start_pos + offset;

    debugln!("* target pos: {}", target_pos);

    let c = find_password_char(seed, target_pos, steps_index, cache);
    cache.insert(target_pos, c);

    debugln!("* target pos: {} -> {}", target_pos, c);

    c
}

fn part2(input: &ParsedInput) -> Output {
    debugln!("{:?}", input);

    let offset = 100_000_000_000_000;
    (input.start + offset..input.start + offset + input.length)
        .map(|i| find_password_char(&input.seed, i, &mut HashMap::new(), &mut HashMap::new()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        parse_input(
            r#"
Seed: abcde
Password start: 60
Password length: 8
        "#
            .trim(),
        )
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&input()), "dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&input()), "edebcaac");
    }

    #[test]
    fn test_find_password_char() {
        let seed = "abcde";
        let mut index = HashMap::new();
        let mut cache = HashMap::new();

        assert_eq!(find_password_char(seed, 2, &mut index, &mut cache), 'c');

        let password = "abcdeacbedccaedebcaecdebca";

        for (i, c) in password.chars().enumerate() {
            assert_eq!(find_password_char(seed, i, &mut index, &mut cache), c);
        }
    }

    #[test]
    fn test_find_step() {
        assert_eq!(find_step(0), (1, 0, 1));
        assert_eq!(find_step(4), (3, 3, 6));
        assert_eq!(find_step(10), (5, 10, 15));
        assert_eq!(find_step(14), (5, 10, 15));
    }
}
