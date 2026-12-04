use std::{collections::HashMap, fs, time::Instant};

use lib::debugln;

type ParsedInput = Vec<Vec<char>>;
type Output = usize;

fn main() {
    let input = input();

    let start = Instant::now();
    println!("Result (part 1): {} [{:?}]", part1(&input), start.elapsed());

    let start = Instant::now();
    println!("Result (part 2): {} [{:?}]", part2(&input), start.elapsed());
}

fn input() -> ParsedInput {
    let input = fs::read_to_string("inputs/day-04.txt").unwrap();
    parse_input(&input)
}

fn parse_input(input: &str) -> ParsedInput {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn check_pattern(pattern: &[char], barcode: &[char]) -> Option<Vec<char>> {
    if pattern.len() > barcode.len() {
        return None;
    }

    let mut pattern: Vec<char> = pattern.to_vec();

    debugln!(" + {:?} on {:?}", pattern, barcode);

    for (i, &b) in barcode.iter().enumerate() {
        let p_i = i % pattern.len();
        let p = pattern[p_i];

        debugln!("  {} <=> {}", p, b);

        // If pattern is a wildcard and barcode is not, we neet to match barcode
        if p == '?' && b != '?' {
            debugln!("  ! forced pattern slot");
            pattern[p_i] = b;
            continue;
        }

        if b != '?' && p != b {
            debugln!("  ! not matched");
            return None;
        }
    }

    debugln!(" -> matching pattern: {:?}", pattern);

    Some(pattern)
}

fn find_n_instructions(barcode: &[char]) -> Output {
    debugln!("--- {} ---", barcode.iter().collect::<String>());

    let n_unknown = barcode.iter().filter(|c| **c == '?').count();

    if n_unknown >= barcode.len() - 1 {
        debugln!(
            "[{}] all-?/nearly-all-? -> 1",
            barcode.iter().collect::<String>()
        );

        return 1;
    }

    // We don't care about the ?? because it the same as if they are at the end (and they will match
    // anything) so the pattern will hold
    let n_unknwown_start = barcode.iter().take_while(|c| **c == '?').count();

    debugln!("* unknowns at start: {}", n_unknwown_start);

    for i in (n_unknwown_start + 1)..barcode.len() + 1 {
        let slice = &barcode[n_unknwown_start..i];
        let trimmed_barcode = &barcode[n_unknwown_start..];

        debugln!("> checking {:?} on {:?}", &slice, &trimmed_barcode);

        if let Some(pattern) = check_pattern(slice, trimmed_barcode) {
            debugln!(
                "[{}] repeating pattern {} -> {}",
                barcode.iter().collect::<String>(),
                pattern.iter().collect::<String>(),
                pattern.len()
            );

            return slice.len();
        }
    }

    0
}

fn part1(input: &ParsedInput) -> Output {
    let mut total = 0;

    for barcode in input {
        total += find_n_instructions(barcode)
    }

    total
}

fn part2(input: &ParsedInput) -> Output {
    let long_barcode = input.concat();

    find_n_instructions(&long_barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> ParsedInput {
        ParsedInput::default()
    }

    #[test]
    fn test_part1() {
        let tests = vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (value, expected) in tests {
            assert_eq!(part1(&parse_input(value)), expected);
        }
    }

    #[test]
    fn test_part2() {
        let tests = vec![(
            r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#,
            16,
        )];

        for (value, expected) in tests {
            assert_eq!(part2(&parse_input(value)), expected);
        }
    }
}
