use std::fmt::Display;

use aoc2026::utils::read_input;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
struct Location {
    x: i64,
    y: i64,
}
fn sum_location(a: &Location, b: &Location) -> Location {
    Location {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

impl Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

mod part1 {
    use super::{Location, sum_location};
    use std::collections::HashMap;

    #[derive(Debug, Clone)]
    enum LocationInstruction {
        AtCoordinate(Location),
        OffsetFrom { offset: Location, from: String },
        Between { a: String, b: String },
    }

    fn parse_input(input: &str) -> HashMap<String, Vec<LocationInstruction>> {
        let lines = input.lines();
        let mut parsed: HashMap<String, Vec<LocationInstruction>> = HashMap::new();
        for line in lines {
            let mut point = line.split("is");
            let starting_point = point.next().unwrap().trim().to_owned();
            let mut point = point.next().unwrap().trim_start().split(" ");
            let discriminant = point.next().unwrap();
            let instruction = match discriminant {
                "at" => {
                    let mut coords = point.next().unwrap().split(',');
                    let x: i64 = coords.next().unwrap().parse().unwrap();
                    let y: i64 = coords.next().unwrap().trim().parse().unwrap();
                    LocationInstruction::AtCoordinate(Location { x, y })
                }
                "between" => {
                    let a = point.next().unwrap().trim().to_owned();
                    point.next();
                    let b = point.next().unwrap().trim().to_owned();
                    LocationInstruction::Between { a, b }
                }
                _ => {
                    let mut offset = discriminant.split(",");
                    let x: i64 = offset.next().unwrap().trim().parse().unwrap();
                    let y: i64 = offset.next().unwrap().trim().parse().unwrap();
                    let offset = Location { x, y };
                    point.next();
                    let from = point.next().unwrap().trim().to_owned();
                    LocationInstruction::OffsetFrom { offset, from }
                }
            };
            parsed.entry(starting_point).or_default().push(instruction);
        }
        parsed
    }

    fn resolve_location(
        name: &str,
        map: &HashMap<String, Vec<LocationInstruction>>,
    ) -> Option<Location> {
        map.get(name)?
            .iter()
            .find_map(|instruction| match instruction {
                LocationInstruction::AtCoordinate(location) => Some(*location),
                LocationInstruction::OffsetFrom { offset, from } => {
                    let location = resolve_location(from, map)?;
                    Some(sum_location(offset, &location))
                }
                LocationInstruction::Between { a, b } => {
                    let a = resolve_location(a, map)?;
                    let b = resolve_location(b, map)?;
                    Some(Location {
                        x: (a.x + b.x) / 2,
                        y: (a.y + b.y) / 2,
                    })
                }
            })
    }

    pub(super) fn solve(input: &str) -> Location {
        let map = parse_input(input);
        resolve_location("SHOVEL", &map).unwrap()
    }
}

mod part2 {
    use super::Location;
    use std::collections::HashMap;

    struct Equation {
        coefficients: HashMap<String, i64>,
        result: Location,
    }

    fn parse_input(input: &str) -> Vec<Equation> {
        let lines = input.lines();
        let mut equations: Vec<Equation> = Vec::with_capacity(input.lines().count());
        for line in lines {
            let mut point = line.split("is");
            let starting_point = point.next().unwrap().trim().to_owned();
            let mut point = point.next().unwrap().trim_start().split(" ");
            let discriminant = point.next().unwrap();
            let equation = match discriminant {
                "at" => {
                    let mut coords = point.next().unwrap().split(',');
                    let x: i64 = coords.next().unwrap().parse().unwrap();
                    let y: i64 = coords.next().unwrap().trim().parse().unwrap();
                    Equation {
                        coefficients: HashMap::from([(starting_point, 1)]),
                        result: Location { x, y },
                    }
                }
                "between" => {
                    // A is between B and C
                    // A = (B + C) / 2
                    // 2A - B - C = (0, 0)
                    let a = point.next().unwrap().trim().to_owned();
                    point.next();
                    let b = point.next().unwrap().trim().to_owned();
                    let coefficients = HashMap::from([(starting_point, 2), (a, -1), (b, -1)]);
                    Equation {
                        coefficients,
                        result: Location { x: 0, y: 0 },
                    }
                }
                _ => {
                    // A is -1,+1 from B
                    // A = B + (-1,+1)
                    // A - B = (-1,+1)
                    let mut offset = discriminant.split(",");
                    let x: i64 = offset.next().unwrap().trim().parse().unwrap();
                    let y: i64 = offset.next().unwrap().trim().parse().unwrap();
                    let offset = Location { x, y };
                    point.next();
                    let from = point.next().unwrap().trim().to_owned();
                    let coefficients = HashMap::from([(starting_point, 1), (from, -1)]);
                    Equation {
                        coefficients,
                        result: offset,
                    }
                }
            };
            equations.push(equation);
        }
        equations
    }

    fn gaussian_elimination(equations: Vec<Equation>, variable: &str) -> Option<Location> {
        let mut variables: Vec<String> = equations.iter().flat_map(|e| e.coefficients.keys().cloned()).collect();
        variables.sort();
        variables.dedup();
        let target = variables.iter().position(|v| v == variable)?;
        let target_name = variables.remove(target);
        variables.push(target_name);
        let n = variables.len();
        let indices: HashMap<&str, usize> = variables.iter().enumerate().map(|(i, v)| (v.as_str(), i)).collect();
        let mut rows: Vec<Vec<f64>> = equations.iter().map(|e| {
            let mut row = vec![0.0; n + 2];
            for (name, coefficient) in &e.coefficients { row[indices[name.as_str()]] = *coefficient as f64; }
            row[n] = e.result.x as f64;
            row[n + 1] = e.result.y as f64;
            row
        }).collect();
        let mut pivot_row = 0;
        let eps = 1e-10;
        for col in 0..n {
            let best = (pivot_row..rows.len()).max_by(|&a, &b| rows[a][col].abs().total_cmp(&rows[b][col].abs()));
            let Some(best) = best else { break };
            if rows[best][col].abs() < eps { continue; }
            rows.swap(pivot_row, best);
            let divisor = rows[pivot_row][col];
            for j in col..n + 2 { rows[pivot_row][j] /= divisor; }
            let pivot = rows[pivot_row].clone();
            for row in rows.iter_mut().skip(pivot_row + 1) {
                let factor = row[col];
                if factor.abs() < eps { continue; }
                for j in col..n + 2 { row[j] -= factor * pivot[j]; }
            }
            pivot_row += 1;
        }
        for row in &rows {
            if row[..n].iter().all(|v| v.abs() < eps) && (row[n].abs() > 1e-6 || row[n + 1].abs() > 1e-6) { return None; }
        }
        let row = rows.iter().find(|row| row[..n - 1].iter().all(|v| v.abs() < eps) && row[n - 1].abs() >= eps)?;
        let x = row[n] / row[n - 1];
        let y = row[n + 1] / row[n - 1];
        if !x.is_finite() || !y.is_finite() || (x - x.round()).abs() > 1e-5 || (y - y.round()).abs() > 1e-5 { return None; }
        Some(Location { x: x.round() as i64, y: y.round() as i64 })
    }

    pub(super) fn solve(input: &str) -> Option<Location> {
        gaussian_elimination(parse_input(input), "X")
    }
}

fn main() {
    let input = read_input("day07");
    println!("Part 1 {}", part1::solve(&input));
    println!("Part 2 {}", part2::solve(&input).expect("X is not uniquely determined"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day07_test");
        assert_eq!(part1::solve(&input), Location { x: 10185, y: 13797 });
    }
}
