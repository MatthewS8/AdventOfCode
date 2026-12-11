use std::collections::HashMap;

use aoc2026::utils::{read_input, run_part};

fn part1(input: &str) -> i64 {
    let lines = input.lines();
    let mut acc: i64 = 2026;
    for line in lines {
        let mut split = line.trim().split(' ');
        split.next();
        split.next();
        let comp = split.next().unwrap();
        if comp == "acc" {
            split.next();
            let x: i64 = split.next().unwrap().parse().unwrap();
            if split.next().is_some() {
                split.next();
                let comp = split.next().unwrap();
                let y: i64 = split.next().unwrap().parse().unwrap();
                if comp == "<" {
                    if acc >= y {
                        continue;
                    }
                } else {
                    if acc <= y {
                        continue;
                    }
                }
            }
            acc += x;
        } else {
            let x: i64 = comp.parse().unwrap();
            split.next();
            split.next();
            if split.next().is_some() {
                split.next();
                let comp = split.next().unwrap();
                let y: i64 = split.next().unwrap().parse().unwrap();
                if comp == "<" {
                    if acc >= y {
                        continue;
                    }
                } else {
                    if acc <= y {
                        continue;
                    }
                }
            }
            acc = x - acc;
        }
    }
    acc
}

type Interval = (i128, i128); // inclusive

enum Operation {
    Add(i128),
    Reflect(i128),
}

impl Operation {
    fn forward(&self, (lo, hi): Interval) -> Interval {
        match self {
            Self::Add(x) => (lo + x, hi + x),
            Self::Reflect(x) => (x - hi, x - lo),
        }
    }

    fn backward(&self, (lo, hi): Interval) -> Interval {
        match self {
            Self::Add(x) => (lo - x, hi - x),
            Self::Reflect(_) => self.forward((lo, hi)),
        }
    }
}

enum Condition {
    Always,
    Less(i128),
    Greater(i128),
}

impl Condition {
    // Split inputs by whether the instruction runs. lo > hi means empty.
    fn split(&self, (lo, hi): Interval) -> (Interval, Interval) {
        match *self {
            Self::Always => ((lo, hi), (1, 0)),
            Self::Less(y) => ((lo, hi.min(y - 1)), (lo.max(y), hi)),
            Self::Greater(y) => ((lo.max(y + 1), hi), (lo, hi.min(y))),
        }
    }
}

struct Step {
    operation: Operation,
    condition: Condition,
    bounds: Interval,
    counts: HashMap<Interval, u64>,
}

// Count inputs in the requested interval that end at 2026.
fn count_locations(steps: &mut [Step], (lo, hi): Interval) -> u64 {
    let Some((step, rest)) = steps.split_first_mut() else {
        return u64::from(lo <= 2026 && 2026 <= hi);
    };
    let range = (lo.max(step.bounds.0), hi.min(step.bounds.1));
    if range.0 > range.1 {
        return 0;
    }
    if let Some(&count) = step.counts.get(&range) {
        return count;
    }

    let (run, skip) = step.condition.split(range);
    let mut count = 0;
    if run.0 <= run.1 {
        count += count_locations(rest, step.operation.forward(run));
    }
    if skip.0 <= skip.1 {
        count += count_locations(rest, skip);
    }
    step.counts.insert(range, count);
    count
}

fn part2(input: &str) -> u64 {
    let mut bounds = (2026, 2026);
    let mut steps = Vec::new();
    for line in input.lines().rev() {
        let tokens: Vec<_> = line.split_whitespace().collect();
        let operation = match &tokens[..5] {
            ["acc", "=", "acc", "+", x] => Operation::Add(x.parse().unwrap()),
            ["acc", "=", x, "-", "acc"] => Operation::Reflect(x.parse().unwrap()),
            _ => panic!("invalid instruction: {line}"),
        };
        let condition = match &tokens[5..] {
            [] => Condition::Always,
            ["if", "acc", "<", y] => Condition::Less(y.parse().unwrap()),
            ["if", "acc", ">", y] => Condition::Greater(y.parse().unwrap()),
            _ => panic!("invalid condition: {line}"),
        };

        // Bound both possible predecessors: the inverse if run, unchanged if skipped.
        let (run, _) = condition.split(operation.backward(bounds));
        let (_, skip) = condition.split(bounds);
        bounds = match (run.0 <= run.1, skip.0 <= skip.1) {
            (true, true) => (run.0.min(skip.0), run.1.max(skip.1)),
            (true, false) => run,
            (false, true) => skip,
            (false, false) => return 0,
        };
        steps.push(Step {
            operation,
            condition,
            bounds,
            counts: HashMap::new(),
        });
    }

    steps.reverse();
    count_locations(&mut steps, bounds)
}

fn main() {
    let input = read_input("day11");

    run_part("Part 1", &input, part1);
    run_part("Part 2", &input, part2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = read_input("day11_test");

        assert_eq!(part1(&input), 3545);
    }

    #[test]
    fn test_part2() {
        let input = read_input("day11_test");

        assert_eq!(part2(&input), 40);
    }
}
