mod days;
mod util;

use std::{env, fs, process};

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
    let rest: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(day) = rest.first().and_then(|d| d.parse::<usize>().ok()) else {
        die("usage: cargo run --release -- <day> [1|2]  |  cargo run -- new <day>  |  cargo test <day>".into());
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
        }
    }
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
