// Registers every src/days/dayNN.rs automatically.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=src/days");
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/days");
    let mut days: Vec<u32> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| {
            let name = e.ok()?.file_name().into_string().ok()?;
            name.strip_prefix("day")?.strip_suffix(".rs")?.parse().ok()
        })
        .collect();
    days.sort();
    let mut out = String::new();
    let mut arms = String::new();
    for d in days {
        out += &format!("#[path = {:?}]\nmod day{d:02};\n", dir.join(format!("day{d:02}.rs")));
        arms += &format!("        {d} => Some((day{d:02}::part1, day{d:02}::part2)),\n");
    }
    out += &format!("pub fn get(day: usize) -> Option<(Solver, Solver)> {{\n    match day {{\n{arms}        _ => None,\n    }}\n}}\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("days.rs"), out).unwrap();
}
