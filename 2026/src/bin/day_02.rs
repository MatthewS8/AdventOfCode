use aoc2026::utils::{read_input, run_part};
use std::collections::{HashMap, hash_map::Entry};

static PATTERN: &str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";

fn part1(input: &str) -> u32 {
    let mut distance = 0u32;
    let mut i = 0;
    for &letter in input.as_bytes() {
        while letter != PATTERN.as_bytes()[i] {
            i += 1;
            distance += 1u32;
            if i >= PATTERN.len() {
                i = 0
            }
        }
        i += 1;
        distance += 1u32;
        if i >= PATTERN.len() {
            i = 0
        }
    }
    distance - 1
}

fn calculate_distance(program: &str, color: char) -> usize {
    program
        .find(color)
        .unwrap_or_else(|| program.len() + PATTERN.find(color).unwrap())
}

fn part2(input: &str) -> u64 {
    let mut distances_by_colors: Vec<HashMap<u8, usize>> = (0..PATTERN.len())
        .map(|_| HashMap::with_capacity(6))
        .collect();

    let colors = b"roygbv";

    let mut acc = 0u64;
    for (index, distances) in distances_by_colors.iter_mut().enumerate() {
        for &color in colors {
            distances.insert(
                color,
                calculate_distance(&PATTERN[index + 1..], color as char) + 1,
            );
        }
    }

    let mut occurrences = HashMap::new();
    for &letter in input.as_bytes() {
        *occurrences.entry(letter).or_insert(0u32) += 1u32;
    }
    let mut position = 0usize;
    for i in 0..input.len() {
        let current_distances = &distances_by_colors[position];
        let mut max_distance = 0;
        let mut max_color: u8 = u8::default();
        for color in colors {
            if occurrences.contains_key(color) {
                let current_distance = current_distances.get(color).unwrap();
                if *current_distance > max_distance {
                    max_distance = *current_distance;
                    max_color = *color;
                }
            }
        }
        if let Entry::Occupied(mut entry) = occurrences.entry(max_color) {
            if *entry.get() <= 1 {
                entry.remove();
            } else {
                *entry.get_mut() -= 1;
            }
        }
        acc += max_distance as u64;
        let max_distance = max_distance as usize;
        position = if position + max_distance >= PATTERN.len() {
            position + max_distance - PATTERN.len()
        } else {
            position + max_distance
        }
    }
    acc
}

fn main() {
    let input = read_input("day02");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day02_test");

        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day02_test");

        assert_eq!(part2(&input), 32);
    }
}
