use aoc2026::utils::{read_input, run_part};
use std::collections::HashMap;

fn part1(input: &str) -> u64 {
    let lines = input.lines();
    let mut occurrences = HashMap::new();
    for line in lines {
        let line: u64 = line.parse().unwrap();
        *occurrences.entry(line).or_insert(1u64) += 1u64;
    }
    let mut entries: Vec<_> = occurrences.iter().collect();

    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));

    entries.iter()
    .take(3)
    .map(|(key, _)| **key)
    .product()    
}

fn part2(input: &str) -> u64 {
    let lines = input.lines();
    let mut occurrences = HashMap::new();
    for line in lines {
        let line: u64 = line.parse().unwrap();
        *occurrences.entry(line).or_insert(1u64) += 1u64;
    }
    let mut entries: Vec<_> = occurrences.iter().collect();

    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));

    entries.iter().rev()
    .take(3)
    .map(|(key, _)| **key)
    .product()
}

fn main() {
    let input = read_input("day01");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day01_test");
        assert_eq!(part1(&input), 186276u64);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day01_test");

        assert_eq!(part2(&input), 193050u64);
    }
}