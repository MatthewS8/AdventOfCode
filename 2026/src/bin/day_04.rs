use aoc2026::utils::{read_input, run_part};

fn common_shortest_substring(s: &str) -> &str {
    if s.len() <= 1 {
        return s;
    }
    let chars = s.as_bytes();
    let mut i = 0;
    let mut watermark = 0;
    
    let mut j = 1;
    while j < s.len() {
        if chars[j] != chars[i] {
            if i > 0 {
                watermark += i;
            } else {
                watermark = j;
                j += 1
            }
            i = 0;
        } else {
            i += 1;
            j += 1;
        }
    }

    &s[0..=watermark]
}

fn generate_combinations(input: &str) -> Vec<String> {
    let mut buffer = input.as_bytes().to_vec();
    let mut results = Vec::new();

    backtrack(&mut buffer, 0, &mut results);

    results
}

fn backtrack(buffer: &mut [u8], start: usize, results: &mut Vec<String>) {
    if let Some(pos) = (start..buffer.len()).find(|&i| buffer[i] == b'?') {
        for &c in b"roygbv" {
            buffer[pos] = c;
            backtrack(buffer, pos + 1, results);
        }

        buffer[pos] = b'?';
    } else {
        results.push(String::from_utf8(buffer.to_vec()).unwrap());
    }
}

fn part1(input: &str) -> u64 {
    let barcodes = input.lines();
    let mut sum = 0u64;
    for barcode in barcodes {
        sum += 
        generate_combinations(barcode)
        .iter()
        .map(|combination| common_shortest_substring(combination.as_str()))
        .map(|s| s.len())
        .min()
        .unwrap() as u64;
    }

    sum
}

fn part_2(input: &str) -> u64 {
    let barcode: Vec<u8> = input.lines().flat_map(str::bytes).collect();

    for length in 1..=barcode.len() {
        let mut pattern = vec![b'?'; length];
        let mut compatible = true;

        for (index, &color) in barcode.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = &mut pattern[index % length];
            if *slot == b'?' {
                *slot = color;
            } else if *slot != color {
                compatible = false;
                break;
            }
        }

        if compatible {
            return length as u64;
        }
    }

    0
}

fn main() {
    let input = read_input("day04");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day04_test");

        assert_eq!(part1(&input), 16);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day04_test");

        assert_eq!(part_2(&input), 16);
    }
}
