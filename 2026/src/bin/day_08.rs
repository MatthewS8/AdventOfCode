use aoc2026::utils::{read_input, run_part};

struct PasswordContraints {
    seed: String,
    start_at: usize,
    length: usize,
}

fn parse_input(input: &str) -> PasswordContraints {
    let mut lines = input.lines();
    let seed = lines.next().unwrap()[6..].to_owned();
    let start_at: usize = lines.next().unwrap()[16..].parse().unwrap();
    let length: usize = lines.next().unwrap()[17..].parse().unwrap();
    PasswordContraints {
        seed,
        start_at,
        length,
    }
}
fn part1(input: &str) -> String {
    let psw = parse_input(input);

    let mut password = String::with_capacity(psw.start_at + psw.length);
    password.push_str(&psw.seed);

    let mut step = 1;
    while password.len() < psw.start_at + psw.length {
        let extracted = password[step - 1..step - 1 + step]
            .chars()
            .rev()
            .collect::<String>();
        password.push_str(&extracted);
        println!("After {step}, {extracted}, {password}");
        step += 1;
    }
    password[psw.start_at - 1..psw.start_at + psw.length - 1].to_owned()
}

fn part2(input: &str) -> String {
    let mut psw = parse_input(input);
    psw.start_at += 100000000000000;

    let seed = psw.seed.as_bytes();
    let seed_len = seed.len() as u128;
    let mut result = String::with_capacity(psw.length);

    for offset in 0..psw.length {
        // Positions are one-based, as in the puzzle input.
        let mut position = psw.start_at as u128 + offset as u128;
        while position > seed_len {
            // Find the first step whose resulting string includes this position.
            let (mut lower, mut upper) = (1_u128, position);
            while lower < upper {
                let middle = lower + (upper - lower) / 2;
                let length = seed_len + middle * (middle + 1) / 2;
                if length >= position {
                    upper = middle;
                } else {
                    lower = middle + 1;
                }
            }
            let step = lower;
            let previous_length = seed_len + step * (step - 1) / 2;
            let offset_in_block = position - previous_length - 1;
            // The source is positions step..=2*step-1, copied backwards.
            position = 2 * step - 1 - offset_in_block;
        }
        result.push(seed[(position - 1) as usize] as char);
    }
    result
}

fn main() {
    let input = read_input("day08");

    //run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day08_test");

        assert_eq!(part1(&input), String::from("dceacbed"));
    }

    #[test]
    fn test_part2() {
        let input = read_input("day08_test");

        assert_eq!(part2(&input), String::from("edebcaac"));
    }
}
