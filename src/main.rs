mod days;
mod util;

use std::{env, fs, process, time::{Duration, Instant}};

fn die(msg: String) -> ! {
    eprintln!("{msg}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let [cmd, day] = &args[..] {
        if cmd == "new" {
            return new_day(day);
        }
    }
    let bench = args.iter().any(|a| a == "-b" || a == "--bench");
    let rest: Vec<&str> = args.iter().map(String::as_str).filter(|a| !a.starts_with('-')).collect();
    let Some(day) = rest.first().and_then(|d| d.parse::<usize>().ok()) else {
        die("usage: cargo run --release -- <day> [1|2] [-b]  |  cargo run -- new <day>  |  cargo test <day>".into());
    };
    let part = rest.get(1).copied();
    let Some((p1, p2)) = days::get(day) else {
        die(format!("day {day} has no src/days/day{day:02}.rs (create it with `cargo run -- new {day}`)"));
    };
    let path = format!("inputs/day{day:02}.txt");
    let input = fs::read_to_string(&path).unwrap_or_else(|e| die(format!("cannot read {path}: {e}")));
    let input = input.trim_end();
    for (n, solver) in [(1, p1), (2, p2)] {
        if part.is_none_or(|p| p == n.to_string()) {
            println!("Part {n}: {}", solver(input));
            if bench {
                bench_it(solver, input);
            }
        }
    }
}

/// Runs the solver for ~1s and prints min / median / runs. Use --release.
fn bench_it(solver: days::Solver, input: &str) {
    let mut times = Vec::new();
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) || times.len() < 5 {
        let t = Instant::now();
        std::hint::black_box(solver(std::hint::black_box(input)));
        times.push(t.elapsed());
    }
    times.sort();
    println!("  min {:?}  median {:?}  ({} runs)", times[0], times[times.len() / 2], times.len());
}

fn new_day(day: &str) {
    let Ok(day) = day.parse::<u32>() else { die("day must be a number".into()) };
    let src = format!("src/days/day{day:02}.rs");
    if fs::metadata(&src).is_ok() {
        die(format!("{src} already exists"));
    }
    fs::write(&src, include_str!("../template/day.rs")).unwrap();
    let f = format!("inputs/day{day:02}.txt");
    if fs::metadata(&f).is_err() {
        fs::write(&f, "").unwrap();
    }
    println!("created {src} and {f}\nadd examples in the examples! block, then: cargo test day{day:02}");
}
