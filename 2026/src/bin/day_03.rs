use std::collections::HashSet;

use aoc2026::utils::{read_input, run_part};

#[derive(Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Position {
    row: usize,
    column: usize,
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Square([Position; 4]);

impl Square {
    fn new(v1: Position, v2: Position, v3: Position, v4: Position) -> Self {
        let mut positions = [v1, v2, v3, v4];
        positions.sort_unstable();
        Self(positions)
    }
}

fn forest_map(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.as_bytes().to_vec()).collect()
}

fn is_in(position: &Position, n: usize, m: usize) -> bool {
    position.row < n && position.column < m
}


fn part1(input: &str) -> u64 {
    let map = forest_map(input);
    let n = map.len();
    let m = map.first().map_or_default(|row| row.len());
    const TREE: u8 = '#' as u8;
    let mut count = 0u64; 
    for i in 0..n {
        for j in 0..m {
            if map[i][j] == TREE {
                for z in i + 1 .. n {
                    if map[z][j] == TREE {
                        let distance = z - i;
                        if is_in(&Position{row: i, column: j + distance}, n, m) && map[i][j + distance] == TREE 
                         && is_in(&Position{row: z, column: j + distance}, n, m) && map[z][j + distance] == TREE {
                            count += 1;
                         }
                    }
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> u64 {
    let map = forest_map(input);
    let n = map.len();
    let m = map.first().map_or_default(|row| row.len());
    const TREE: u8 = '#' as u8;
    let mut squares: HashSet<Square> = HashSet::new();
    for i in 0..n {
        for j in 0..m {
            if map[i][j] == TREE {
                for z in i + 1 .. n {
                    // Diagonal.
                    for t in 0..m {
                        if map[z][t] == TREE {
                            let dx = z as i64 - i as i64;
                            let dy = t as i64 - j as i64;
                            let row_sum = i as i64 + z as i64;
                            let column_sum = j as i64 + t as i64;
                            let coordinates = [row_sum - dy, column_sum + dx,
                                               row_sum + dy, column_sum - dx];
                            if coordinates.iter().any(|&value| value < 0 || value % 2 != 0) {
                                continue;
                            }
                            let v1 = Position{row: i, column: j};
                            let v2 = Position{row: (coordinates[0] / 2) as usize, column: (coordinates[1] / 2) as usize};
                            let v3 = Position{row: z, column: t};
                            let v4 = Position{row: (coordinates[2] / 2) as usize, column: (coordinates[3] / 2) as usize};
                            if is_in(&v2, n, m) && map[v2.row][v2.column] == TREE 
                            && is_in(&v4, n, m) && map[v4.row][v4.column] == TREE {
                                squares.insert(Square::new(v1, v2, v3, v4));
                            }
                        }
                    }
                }
            }
        }
    }

    squares.len() as u64
}

fn main() {
    let input = read_input("day03");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day03_test");

        assert_eq!(part1(&input), 30);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day03_test");

        assert_eq!(part2(&input), 5);
    }
}
