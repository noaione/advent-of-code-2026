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
    let example = args.iter().any(|a| a == "-e" || a == "--example");
    let rest: Vec<&str> = args.iter().map(String::as_str).filter(|a| !a.starts_with('-')).collect();
    let Some(day) = rest.first().and_then(|d| d.parse::<usize>().ok()) else {
        die("usage: cargo run --release -- <day> [1|2] [-e]  |  cargo run -- new <day>".into());
    };
    let part = rest.get(1).copied();
    let Some((p1, p2)) = days::get(day) else {
        die(format!("day {day} has no src/days/day{day:02}.rs (create it with `cargo run -- new {day}`)"));
    };
    // -e: run inputs/dayNN.example.txt and compare with the lines of inputs/dayNN.expected.txt
    let (path, expected) = if example {
        let exp = fs::read_to_string(format!("inputs/day{day:02}.expected.txt")).unwrap_or_default();
        (format!("inputs/day{day:02}.example.txt"), exp)
    } else {
        (format!("inputs/day{day:02}.txt"), String::new())
    };
    let input = fs::read_to_string(&path).unwrap_or_else(|e| die(format!("cannot read {path}: {e}")));
    let input = input.trim_end();
    let mut expected = expected.lines().map(str::trim);
    for (n, solver) in [(1, p1), (2, p2)] {
        let want = expected.next().filter(|s| !s.is_empty());
        if part.is_some_and(|p| p != n.to_string()) {
            continue;
        }
        let got = solver(input);
        match want {
            Some(w) if w == got => println!("Part {n}: {got}  OK"),
            Some(w) => println!("Part {n}: {got}  MISMATCH (expected {w})"),
            None => println!("Part {n}: {got}"),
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
    for ext in ["txt", "example.txt", "expected.txt"] {
        let f = format!("inputs/day{day:02}.{ext}");
        if fs::metadata(&f).is_err() {
            fs::write(&f, "").unwrap();
        }
    }
    println!("created {src} and inputs/day{day:02}.{{txt,example.txt,expected.txt}}\nexpected.txt: line 1 = part 1 answer, line 2 = part 2 (blank = unknown)\nrun: cargo run -- {day} [-e]");
}
