use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

const TEMPLATE: &str = include_str!("template.txt");

fn usage() -> ! {
    eprintln!("Usage:\n  cargo scaffold <day>\n  cargo solve <day> [--release]");
    std::process::exit(1);
}

fn parse_day(value: Option<String>) -> u8 {
    let day = value
        .unwrap_or_else(|| usage())
        .parse::<u8>()
        .unwrap_or_else(|_| usage());

    if !(1..=25).contains(&day) {
        eprintln!("Day must be between 1 and 25.");
        std::process::exit(1);
    }

    day
}

fn scaffold(day: u8) -> io::Result<()> {
    fs::create_dir_all("src/bin")?;
    fs::create_dir_all("inputs")?;
    fs::create_dir_all("examples")?;

    let day_name = format!("{day:02}");
    let source_path = format!("src/bin/{day_name}.rs");
    let input_path = format!("inputs/{day_name}.txt");
    let example_path = format!("examples/{day_name}.txt");

    write_new(&source_path, &TEMPLATE.replace("%DAY%", &day.to_string()))?;
    write_new(&input_path, "")?;
    write_new(&example_path, "")?;

    println!("Created {source_path}");
    println!("Created {input_path}");
    println!("Created {example_path}");
    Ok(())
}

fn write_new(path: impl AsRef<Path>, contents: &str) -> io::Result<()> {
    let path = path.as_ref();
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(contents.as_bytes())
}

fn solve(day: u8, release: bool) -> io::Result<()> {
    let day = format!("{day:02}");
    let mut command = Command::new("cargo");
    command.arg("run").arg("--quiet").arg("--bin").arg(&day);

    if release {
        command.arg("--release");
    }

    let status = command.status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }

    Ok(())
}

fn main() {
    let mut args = env::args().skip(1);
    let result = match args.next().as_deref() {
        Some("scaffold") => {
            let day = parse_day(args.next());
            if args.next().is_some() {
                usage();
            }
            scaffold(day)
        }
        Some("solve") => {
            let day = parse_day(args.next());
            let release = match args.next().as_deref() {
                Some("--release") => true,
                Some(_) => usage(),
                None => false,
            };
            if args.next().is_some() {
                usage();
            }
            solve(day, release)
        }
        _ => usage(),
    };

    if let Err(error) = result {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
