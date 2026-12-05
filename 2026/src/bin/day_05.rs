use std::{collections::HashSet, ops::Shr};

use aoc2026::utils::{read_input, run_part};

#[derive(Debug, Clone, Copy)]
enum Operation {
    Digit(u8),
    Times(u8),
    DividedBy(u8),
    ReplaceAll(u8, u8),
    Octal,
    Bksp,
}

impl Operation {
    fn new(op: &str) -> Self {
        //[op]
        let inner = op
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
            .trim();

        if let Some(rest) = inner.strip_prefix('*') {
            let val = rest.trim().parse().ok().unwrap();
            return Operation::Times(val);
        }

        if let Some(rest) = inner.strip_prefix('/') {
            let val = rest.trim().parse().ok().unwrap();
            return Operation::DividedBy(val);
        }

        if let Some((left, right)) = inner.split_once("->") {
            let start = left.trim().parse().ok().unwrap();
            let end = right.trim().parse().ok().unwrap();
            return Operation::ReplaceAll(start, end);
        }

        if matches!(inner, "oct") {
            return Operation::Octal;
        }

        if matches!(inner, "bksp") {
            return Operation::Bksp;
        }

        let single = inner.parse().ok().unwrap();
        Operation::Digit(single)
    }
}

fn do_op(current: &Operation, display_value: u64) -> Option<u64> {
    match *current {
        Operation::Digit(d) => return Some(display_value * 10 + d as u64),
        Operation::Times(d) => return Some(display_value * d as u64),
        Operation::DividedBy(d) => return display_value.checked_div(d as u64),
        Operation::ReplaceAll(from, to) => {
            return display_value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .ok();
        }
        Operation::Octal => {
            let mut result = 0;
            let mut place = 1;
            let mut n = display_value;

            while n > 0 {
                result += (n % 8) * place;
                n /= 8;
                place *= 10;
            }

            return Some(result);
        }
        Operation::Bksp => return Some(display_value / 10),
    }
}

fn part1(input: &str) -> u64 {
    let operations: Vec<_> = input
        .split_whitespace()
        .map(|op| Operation::new(op))
        .collect();
    let mut values = HashSet::new();

    for op1 in &operations {
        let r = do_op(op1, 0);

        if r.is_some() {
            values.insert(r.unwrap());
        }

        for op2 in &operations {
            let s = do_op(op2, r.unwrap());

            if s.is_some() {
                values.insert(r.unwrap());
            }

            for op3 in &operations {
                let r = do_op(op3, s.unwrap());

                if r.is_some() {
                    values.insert(r.unwrap());
                }
            }
        }
    }
    // let mut debug: Vec<u64> = values.iter().copied().collect();
    // debug.sort_unstable();
    // println!("{:?}", debug);
    values.iter().sum()
}

fn part2(input: &str) -> u64 {
    let operations: Vec<_> = input
        .split_whitespace()
        .map(|op| Operation::new(op))
        .collect();

    let mut values = HashSet::new();
    let mut prev_values = HashSet::new();

    for op in &operations {
        let res = do_op(op, 0).unwrap_or_default();
        values.insert(res);
        prev_values.insert(res);
    }

    while !prev_values.is_empty() {
        let mut next_values = HashSet::new();

        for value in prev_values {
            for op in &operations {
                let res = do_op(op, value).unwrap_or_default();

                if res <= 9999 && values.insert(res) {
                    next_values.insert(res);
                }
            }
        }

        prev_values = next_values;
    }

    // let mut debug: Vec<u64> = values.iter().copied().collect();
    // debug.sort_unstable();
    // println!("{:?}", debug);

    values.iter().sum()
}
fn main() {
    let input = read_input("day05");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day05_test");

        assert_eq!(part1(&input), 4268);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day05_test");

        assert_eq!(part2(&input), 35332647);
    }
}
