use aoc2026::utils::{read_input, run_part};

fn part1(input: &str) -> u64 {
    todo!()
}

fn part2(input: &str) -> u64 {
    todo!()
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

        assert_eq!(part1(&input), 0);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day01_test");

        assert_eq!(part2(&input), 0);
    }
}
