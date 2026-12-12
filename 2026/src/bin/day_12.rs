use aoc2026::utils::{read_input, run_part};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

#[derive(Debug)]
struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(input: &str) -> HashMap<char, Room> {
    let mut rooms: HashMap<char, Room> = HashMap::new();
    let mut lines = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .peekable();

    while let Some(header) = lines.next() {
        let name = header.split('"').nth(1).unwrap().chars().next().unwrap();
        let mut recursive = Vec::new();
        let mut mundane = Vec::new();

        while let Some(&line) = lines.peek() {
            if line.starts_with("Room ") {
                break;
            }
            let row = lines.next().unwrap().as_bytes().to_vec();
            if row.iter().all(|&cell| cell == b'#' || cell == b'.') {
                mundane.push(row);
            } else {
                recursive.push(row);
            }
        }
        rooms.insert(name, Room { recursive, mundane });
    }
    rooms
}

// Door order: top, right, bottom, left. None means unreachable.
fn doorway_distances(grid: &[Vec<u8>]) -> [[Option<u64>; 4]; 4] {
    let h = grid.len();
    let w = grid[0].len();
    let doors = [
        (0, (0..w).find(|&x| grid[0][x] == b'.').unwrap()),
        ((0..h).find(|&y| grid[y][w - 1] == b'.').unwrap(), w - 1),
        (h - 1, (0..w).find(|&x| grid[h - 1][x] == b'.').unwrap()),
        ((0..h).find(|&y| grid[y][0] == b'.').unwrap(), 0),
    ];
    let mut result = [[None; 4]; 4];
    for (i, &(y, x)) in doors.iter().enumerate() {
        let mut distances = vec![vec![None; w]; h];
        distances[y][x] = Some(0u64);
        let mut queue = VecDeque::from([(y, x)]);
        while let Some((y, x)) = queue.pop_front() {
            let distance = distances[y][x].unwrap();
            for (dy, dx) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
                let ny = y as isize + dy;
                let nx = x as isize + dx;
                if ny >= 0 && nx >= 0 && (ny as usize) < h && (nx as usize) < w {
                    let (ny, nx) = (ny as usize, nx as usize);
                    if grid[ny][nx] == b'.' && distances[ny][nx].is_none() {
                        distances[ny][nx] = Some(distance + 1);
                        queue.push_back((ny, nx));
                    }
                }
            }
        }
        for (j, &(y, x)) in doors.iter().enumerate() {
            result[i][j] = distances[y][x];
        }
    }
    result
}

type DoorTable = [[Option<u64>; 4]; 4];

fn template_search(
    grid: &[Vec<u8>],
    tables: &HashMap<char, DoorTable>,
    sources: &[usize],
) -> Vec<u64> {
    let n = grid.len();
    let mut best = vec![u64::MAX; n * n * 4];
    let mut heap = BinaryHeap::new();
    for &source in sources {
        best[source] = 0;
        heap.push(Reverse((0, source)));
    }
    while let Some(Reverse((distance, node))) = heap.pop() {
        if distance != best[node] {
            continue;
        }
        let (cell, side) = (node / 4, node % 4);
        let (y, x) = (cell / n, cell % n);
        let mut relax = |next: usize, cost: u64| {
            let candidate = distance + cost;
            if candidate < best[next] {
                best[next] = candidate;
                heap.push(Reverse((candidate, next)));
            }
        };
        for target in 0..4 {
            if let Some(cost) = tables[&(grid[y][x] as char)][side][target] {
                relax(cell * 4 + target, cost);
            }
        }
        let (dy, dx) = [(-1, 0), (0, 1), (1, 0), (0, -1)][side];
        let (ny, nx) = (y as isize + dy, x as isize + dx);
        if ny >= 0 && nx >= 0 && ny < n as isize && nx < n as isize {
            relax((ny as usize * n + nx as usize) * 4 + (side + 2) % 4, 1);
        }
    }
    best
}

fn fewest_steps(rooms: &HashMap<char, Room>, expansions: usize) -> u64 {
    let mut tables: HashMap<char, DoorTable> = rooms
        .iter()
        .map(|(&c, r)| (c, doorway_distances(&r.mundane)))
        .collect();
    for _ in 0..expansions {
        tables = rooms
            .iter()
            .map(|(&name, room)| {
                let n = room.recursive.len();
                let m = n / 2;
                let doors = [
                    (m * 4),
                    (m * n + n - 1) * 4 + 1,
                    ((n - 1) * n + m) * 4 + 2,
                    (m * n) * 4 + 3,
                ];
                let mut table = [[None; 4]; 4];
                for from in 0..4 {
                    let distances = template_search(&room.recursive, &tables, &[doors[from]]);
                    for to in 0..4 {
                        table[from][to] =
                            (distances[doors[to]] != u64::MAX).then_some(distances[doors[to]]);
                    }
                }
                (name, table)
            })
            .collect();
    }
    let grid = &rooms[&'T'].recursive;
    let n = grid.len();
    let sources: Vec<_> = (0..n).map(|y| y * n * 4 + 3).collect();
    let dist = template_search(grid, &tables, &sources);
    (0..n).map(|y| dist[(y * n + n - 1) * 4 + 1]).min().unwrap()
}

fn part1(input: &str) -> u64 {
    fewest_steps(&parse(input), 8)
}

fn part2(input: &str) -> u64 {
    todo!()
}

fn main() {
    let input = read_input("day12");

    run_part("Part 1", &input, part1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day12_test");

        assert_eq!(fewest_steps(&parse(&input), 0), 40);
        assert_eq!(part1(&input), 19_472_200);
    }
    #[test]
    fn test_part2() {
        let input = read_input("day12_test");

        assert_eq!(part2(&input), 0);
    }
}
