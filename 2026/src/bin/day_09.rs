use std::collections::HashSet;

use aoc2026::utils::{read_input, run_part};

const DAMAGED: u8 = '.' as u8;

fn is_in(row: i32, col: i32, n: usize, m: usize) -> bool {
    row >= 0 && row < n as i32 && col >= 0 && col < m as i32
}

fn calculate_time(matrix: &[Vec<u8>]) -> u64 {
    let mut result = 0u64;
    for (i, row) in matrix.iter().enumerate() {
        for (j, symbol) in row.iter().enumerate() {
            let base = match symbol {
                b'|' => 2, b'-' => 3, b'F' => 5,
                b'7' => 7, b'L' => 11, b'J' => 13,
                _ => 0,
            };
            result += base * (1 + i as u64 + 1000 * j as u64);
        }
    }
    result
}

fn part1(input: &str) -> u64 {
    let mut matrix: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();

    let n = matrix.len();
    let m = matrix[0].len();

    if matrix[0][0] == DAMAGED {
        matrix[0][0] = 'F' as u8;
    }

    if matrix[0][m - 1] == DAMAGED {
        matrix[0][m - 1] = '7' as u8;
    }

    if matrix[n - 1][0] == DAMAGED {
        matrix[n - 1][0] = 'L' as u8;
    }

    if matrix[n - 1][m - 1] == DAMAGED {
        matrix[n - 1][m - 1] = 'J' as u8;
    }

    let mut changed = true;

    while changed {
        changed = false;
        for row in 0..n {
            for col in 0..m {
                if matrix[row][col] != DAMAGED {
                    continue;
                }
                // Check the neighboring traces and set `changed` when resolved.
                let mut candidates = HashSet::from([b'|', b'-', b'F', b'7', b'L', b'J']);
                let top = is_in(row as i32 - 1, col as i32, n, m);
                if !top || (top && matches!(matrix[row - 1][col], b'#' | b'-' | b'L' | b'J')) {
                    candidates.remove(&b'|');
                    candidates.remove(&b'L');
                    candidates.remove(&b'J');
                }
                if top && matches!(matrix[row - 1][col], b'|' | b'F' | b'7') {
                    candidates.remove(&b'-');
                    candidates.remove(&b'F');
                    candidates.remove(&b'7');
                }
                let right = is_in(row as i32, col as i32 + 1, n, m);
                if !right || (right && matches!(matrix[row][col + 1], b'#' | b'|' | b'F' | b'L')) {
                    candidates.remove(&b'-');
                    candidates.remove(&b'F');
                    candidates.remove(&b'L');
                }
                if right && matches!(matrix[row][col + 1], b'-' | b'7' | b'J') {
                    candidates.remove(&b'|');
                    candidates.remove(&b'J');
                    candidates.remove(&b'7');
                }
                let down = is_in(row as i32 + 1, col as i32, n, m);
                if !down || (down && matches!(matrix[row + 1][col], b'#' | b'-' | b'F' | b'7')) {
                    candidates.remove(&b'|');
                    candidates.remove(&b'F');
                    candidates.remove(&b'7');
                }
                if down && matches!(matrix[row + 1][col], b'|' | b'L' | b'J') {
                    candidates.remove(&b'-');
                    candidates.remove(&b'J');
                    candidates.remove(&b'L');
                }
                let left = is_in(row as i32, col as i32 - 1, n, m);
                if !left || (left && matches!(matrix[row][col - 1], b'#' | b'|' | b'J' | b'7')) {
                    candidates.remove(&b'-');
                    candidates.remove(&b'J');
                    candidates.remove(&b'7');
                }
                if left && matches!(matrix[row][col - 1], b'-' | b'F' | b'L') {
                    candidates.remove(&b'|');
                    candidates.remove(&b'F');
                    candidates.remove(&b'L');
                }
                if candidates.len() == 1 {
                    changed = true;
                    matrix[row][col] = candidates.drain().last().unwrap();
                }
            }
        }
    }

    calculate_time(&matrix)
}

type Candidates = Vec<Vec<HashSet<u8>>>;

// Direction order: up, right, down, left.
fn connections(tile: u8) -> u8 {
    match tile {
        b'|' => 0b0101, b'-' => 0b1010,
        b'F' => 0b0110, b'7' => 0b1100,
        b'L' => 0b0011, b'J' => 0b1001,
        b'#' => 0,
        _ => unreachable!("unknown tile"),
    }
}

const DIRECTIONS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

// Repeatedly remove incompatible candidates. Return false on a contradiction.
fn propagate(board: &mut Candidates) -> bool {
    let height = board.len();
    let width = board[0].len();
    loop {
        let mut changed = false;
        for row in 0..height {
            for col in 0..width {
                let mut allowed = board[row][col].clone();
                allowed.retain(|&tile| {
                    DIRECTIONS.iter().enumerate().all(|(direction, &(dr, dc))| {
                        let connects = connections(tile) & (1 << direction) != 0;
                        let r = row as i32 + dr;
                        let c = col as i32 + dc;
                        if !is_in(r, c, height, width) {
                            return !connects;
                        }
                        board[r as usize][c as usize].iter().any(|&neighbor| {
                            let back = connections(neighbor) & (1 << ((direction + 2) % 4)) != 0;
                            connects == back
                        })
                    })
                });
                if allowed.is_empty() { return false; }
                if allowed.len() != board[row][col].len() {
                    board[row][col] = allowed;
                    changed = true;
                }
            }
        }
        if !changed { return !has_premature_loop(board); }
    }
}

// A closed fixed circuit cannot later connect to any remaining trace.
fn has_premature_loop(board: &Candidates) -> bool {
    let height = board.len();
    let width = board[0].len();
    let total = board.iter().flatten().filter(|cell| !cell.contains(&b'#')).count();
    let mut visited = HashSet::new();
    for r in 0..height {
        for c in 0..width {
            if board[r][c].len() != 1 || board[r][c].contains(&b'#') || visited.contains(&(r,c)) { continue; }
            let mut stack = vec![(r,c)];
            let mut count = 0;
            let mut closed = true;
            while let Some((row,col)) = stack.pop() {
                if !visited.insert((row,col)) { continue; }
                count += 1;
                let mask = connections(*board[row][col].iter().next().unwrap());
                for (dir, &(dr,dc)) in DIRECTIONS.iter().enumerate() {
                    if mask & (1 << dir) == 0 { continue; }
                    let nr = row as i32 + dr;
                    let nc = col as i32 + dc;
                    if !is_in(nr,nc,height,width) { closed = false; continue; }
                    let (nr,nc) = (nr as usize,nc as usize);
                    if board[nr][nc].len() != 1 { closed = false; }
                    else if !board[nr][nc].contains(&b'#') { stack.push((nr,nc)); }
                    else { closed = false; }
                }
            }
            if closed && count < total { return true; }
        }
    }
    false
}

// Validate that all trace tiles belong to one closed circuit.
fn is_single_loop(board: &Candidates) -> bool {
    let height = board.len();
    let width = board[0].len();
    let tiles: Vec<Vec<u8>> = board.iter().map(|row| row.iter().map(|cell| {
        if cell.len() == 1 { *cell.iter().next().unwrap() } else { b'?' }
    }).collect()).collect();
    if tiles.iter().flatten().any(|&tile| tile == b'?') { return false; }
    let total = tiles.iter().flatten().filter(|&&tile| tile != b'#').count();
    let Some(start) = (0..height).flat_map(|r| (0..width).map(move |c| (r, c)))
        .find(|&(r, c)| tiles[r][c] != b'#') else { return false };
    let mut visited = HashSet::new();
    let mut stack = vec![start];
    while let Some((r, c)) = stack.pop() {
        if !visited.insert((r, c)) { continue; }
        let mask = connections(tiles[r][c]);
        if mask.count_ones() != 2 { return false; }
        for (dir, &(dr, dc)) in DIRECTIONS.iter().enumerate() {
            if mask & (1 << dir) == 0 { continue; }
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if !is_in(nr, nc, height, width) { return false; }
            let (nr, nc) = (nr as usize, nc as usize);
            if connections(tiles[nr][nc]) & (1 << ((dir + 2) % 4)) == 0 { return false; }
            stack.push((nr, nc));
        }
    }
    visited.len() == total
}

fn search(mut board: Candidates) -> Option<Candidates> {
    if !propagate(&mut board) {
        return None;
    }

    let choice = board.iter().enumerate().flat_map(|(row, cells)| {
        cells.iter().enumerate().filter_map(move |(col, candidates)| {
            (candidates.len() > 1).then_some((row, col, candidates.len()))
        })
    }).min_by_key(|&(_, _, count)| count);

    if let Some((row, col, _)) = choice {
        let mut options: Vec<u8> = board[row][col].iter().copied().collect();
        options.sort_unstable();
        for trace in options {
            let mut next = board.clone();
            next[row][col] = HashSet::from([trace]);
            if let Some(solution) = search(next) {
                return Some(solution);
            }
        }
        None
    } else if is_single_loop(&board) {
        Some(board)
    } else {
        None
    }
}

fn part2(input: &str) -> u64 {
    let candidates: Candidates = input.lines().map(|line| {
        line.bytes().map(|tile| match tile {
            b'.' => HashSet::from([b'|', b'-', b'F', b'7', b'L', b'J']),
            b'#' => HashSet::from([b'#']),
            trace => HashSet::from([trace]),
        }).collect()
    }).collect();
    let solved = search(candidates).expect("no single-loop solution");
    let matrix: Vec<Vec<u8>> = solved.iter().map(|row| {
        row.iter().map(|cell| cell.iter().next().copied().unwrap_or(b'#')).collect()
    }).collect();
    calculate_time(&matrix)
}

fn main() {
    let input = read_input("day09");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
     fn test_part1() {
        let input = read_input("day09_test");

        assert_eq!(part1(&input), 1853455);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day09_test");

        assert_eq!(part2(&input), 2663193);
    }
}
