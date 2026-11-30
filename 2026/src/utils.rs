use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::time::Instant;

pub fn read_input(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("{name}.txt"));

    fs::read_to_string(&path)
        .unwrap_or_else(|err| {
            panic!("Failed to read {}: {err}", path.display())
        })
}

pub fn run_part<T: Display>(
    name: &str,
    input: &str,
    solve: impl FnOnce(&str) -> T,
) {
    let start = Instant::now();
    let result = solve(input);
    let elapsed = start.elapsed();

    println!("{name}: {result} ({elapsed:?})");
}
