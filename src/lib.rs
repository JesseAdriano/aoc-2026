use std::fmt::Display;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

pub fn read_file(folder: &str, day: u8) -> String {
    let path = PathBuf::from(folder).join(format!("{day:02}.txt"));
    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()))
}

pub fn run_part<T: Display>(name: &str, solve: fn(&str) -> Option<T>, input: &str) {
    let started = Instant::now();
    let result = solve(input);
    let elapsed = started.elapsed();

    match result {
        Some(answer) => println!("{name}: {answer} ({elapsed:.2?})"),
        None => println!("{name}: not solved ({elapsed:.2?})"),
    }
}

#[macro_export]
macro_rules! solution {
    ($day:expr) => {
        const DAY: u8 = $day;

        fn main() {
            let input = $crate::read_file("inputs", DAY);
            $crate::run_part("Part 1", part_one, &input);
            $crate::run_part("Part 2", part_two, &input);
        }
    };
}
