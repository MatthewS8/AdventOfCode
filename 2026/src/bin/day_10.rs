use std::collections::{HashSet, VecDeque};

use aoc2026::utils::{read_input, run_part};

fn part1(input: &str) -> u64 {
    let normalized = input.replace("\r\n", "\n");
    let runtime = tokio::runtime::Builder::new_multi_thread().build().expect("Tokio runtime");
    runtime.block_on(async {
        let tasks: Vec<_> = normalized.split("\n\n").filter(|block| !block.trim().is_empty())
            .map(|block| {
                let block = block.to_owned();
                tokio::task::spawn_blocking(move || solve_block(&block))
            }).collect();
        let mut product = 1_u64;
        for task in tasks {
            let total = task.await.expect("region task panicked");
            product = product.checked_mul(total).expect("product overflows u64");
        }
        product
    })
}

fn solve_block(block: &str) -> u64 {
        let matrix: Vec<Vec<u8>> = block.lines().map(|line| line.as_bytes().to_vec()).collect();
        let n = matrix.len();

        // robots starting position (row, col)
        let robots: Vec<(usize, usize)> = matrix
            .iter()
            .enumerate()
            .flat_map(|(row_index, row)| {
                row.iter().enumerate().filter_map(move |(col_index, &cell)| {
                    (cell == b'@').then_some((row_index, col_index))
                })
            })
            .collect();

        let mut queues: Vec<VecDeque<((usize, usize), u64)>> = robots.iter()
            .map(|&position| VecDeque::from([(position, 0)])).collect();
        let mut visited: Vec<HashSet<(usize, usize)>> = robots.iter()
            .map(|&position| HashSet::from([position])).collect();
        let mut distances = vec![None; robots.len()];

        while distances.iter().any(Option::is_none) {
            let mut progressed = false;
            for i in 0..robots.len() {
                if distances[i].is_some() { continue; }
                let Some(((row, col), distance)) = queues[i].pop_front() else { continue };
                progressed = true;
                if matrix[row][col] == b'S' {
                    distances[i] = Some(distance);
                    continue;
                }
                for (dr, dc) in [(-1_isize, 0_isize), (1, 0), (0, -1), (0, 1)] {
                    let Some(next_row) = row.checked_add_signed(dr) else { continue };
                    let Some(next_col) = col.checked_add_signed(dc) else { continue };
                    if next_row >= n || next_col >= matrix[next_row].len() { continue; }
                    if matches!(matrix[next_row][next_col], b'.' | b'S') && visited[i].insert((next_row, next_col)) {
                        queues[i].push_back(((next_row, next_col), distance + 1));
                    }
                }
            }
            assert!(progressed, "a robot cannot reach a shelter");
        }
        distances.into_iter().map(Option::unwrap).sum()
}

fn part2(input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = read_input("day10");

    run_part("Part 1", &input, part1);
    // run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day10_test");

        assert_eq!(part1(&input), 48384);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day10_test");

        assert_eq!(part2(&input), 0);
    }
}
