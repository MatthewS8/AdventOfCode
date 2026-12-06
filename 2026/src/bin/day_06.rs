use aoc2026::utils::{read_input, run_part};

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LightLocation {
    row: u32,
    col: u32,
}

impl Display for LightLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

fn bfs(from: u32, graph: &HashMap<u32, HashSet<u32>>) -> HashMap<u32, u32> {
    let mut distances = HashMap::from([(from, 0)]);
    let mut queue = VecDeque::from([from]);

    while let Some(node) = queue.pop_front() {
        let next_distance = distances[&node] + 1;
        for &neighbor in &graph[&node] {
            if let std::collections::hash_map::Entry::Vacant(entry) = distances.entry(neighbor) {
                entry.insert(next_distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

fn part1(input: &str) -> u32 {
    let lines = input.lines();
    let mut adj_map: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in lines {
        let mut parts = line.split('-');
        let node: u32 = parts.next().unwrap().parse().unwrap();
        let neighbors = parts.next().unwrap().split(',');
        for neighbor in neighbors {
            let neighbor: u32 = neighbor.parse().unwrap();
            adj_map.entry(node).or_default().insert(neighbor);
            adj_map.entry(neighbor).or_default().insert(node);
        }
    }
    let corners: Vec<u32> = adj_map
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect();
    for (&node, adj_set) in &adj_map {
        if adj_set.len() != 4 {
            continue;
        }

        let distances = bfs(node, &adj_map);
        let distance_1 = distances[&corners[0]];
        let distance_2 = distances[&corners[1]];
        let distance_3 = distances[&corners[2]];
        let distance_4 = distances[&corners[3]];
        if distance_1 == distance_2 && distance_1 == distance_3 && distance_1 == distance_4 {
            return node;
        }
    }
    return 0;
}

fn part2(
    input: &str,
    one_location: LightLocation,
    two_location: LightLocation,
    three_location: LightLocation,
    target: u32,
) -> LightLocation {
    let lines = input.lines();
    let mut adj_map: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in lines {
        let mut parts = line.split('-');
        let node: u32 = parts.next().unwrap().parse().unwrap();
        let neighbors = parts.next().unwrap().split(',');
        for neighbor in neighbors {
            let neighbor: u32 = neighbor.parse().unwrap();
            adj_map.entry(node).or_default().insert(neighbor);
            adj_map.entry(neighbor).or_default().insert(node);
        }
    }
    let corners: Vec<u32> = adj_map
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .collect();
    // Now I have to understand the orientation of the matrix
    let distance_from_corners: Vec<(u32, HashMap<u32, u32>)> = corners
        .iter()
        .map(|&corner| (corner, bfs(corner, &adj_map)))
        .collect();
    let first_corner = &distance_from_corners[0];
    let side_steps = adj_map.len().isqrt() - 1;
    let same_line_corner = first_corner
        .1
        .iter()
        .find(|&(node, &distance)| corners.contains(node) && distance as usize == side_steps)
        .unwrap();
    let same_line_corner = distance_from_corners.iter().find(|(corner, _)| corner == same_line_corner.0).unwrap();

    // Choose a temporary orientation: first_corner is (0, 0), and the
    // adjacent corner lies at (0, side_steps).
    let temporary_location = |light: u32| {
        let d_first = i64::from(first_corner.1[&light]);
        let d_second = i64::from(same_line_corner.1[&light]);
        let col = (d_first - d_second + side_steps as i64) / 2;
        (d_first - col, col)
    };
    let known = [(1, one_location), (2, two_location), (3, three_location)];

    // Try rotations and reflections, translating each to match light 1.
    for swap in [false, true] {
        for row_sign in [-1_i64, 1] {
            for col_sign in [-1_i64, 1] {
                let transform = |(row, col): (i64, i64)| {
                    let (row, col) = if swap { (col, row) } else { (row, col) };
                    (row * row_sign, col * col_sign)
                };
                let origin = transform(temporary_location(1));
                let offset = (i64::from(known[0].1.row) - origin.0, i64::from(known[0].1.col) - origin.1);
                let matches = known.iter().all(|(light, location)| {
                    let (row, col) = transform(temporary_location(*light));
                    row + offset.0 == i64::from(location.row) && col + offset.1 == i64::from(location.col)
                });
                if matches {
                    let (row, col) = transform(temporary_location(target));
                    return LightLocation {
                        row: (row + offset.0).try_into().expect("negative target row"),
                        col: (col + offset.1).try_into().expect("negative target column"),
                    };
                }
            }
        }
    }
    panic!("known light locations do not match any grid orientation")
}

fn main() {
    let input = read_input("day06");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, |input| {
        part2(
            input,
            LightLocation { row: 47, col: 30 },
            LightLocation { row: 29, col: 59 },
            LightLocation { row: 56, col: 35 },
            2026,
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day06_test");

        assert_eq!(part1(&input), 6);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day06_test");

        assert_eq!(
            part2(
                &input,
                LightLocation { row: 11, col: 20 },
                LightLocation { row: 10, col: 22 },
                LightLocation { row: 12, col: 20 },
                7,
            ),
            LightLocation { row: 12, col: 22 }
        );
    }
}
