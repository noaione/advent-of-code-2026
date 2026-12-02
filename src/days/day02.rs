#[allow(unused_imports)]
use crate::util::*;

const PATTERN: &str = "roygbv";
const PATTERN_REVERSE: &str = "rvbgyo"; // Reverse pattern (except `r`)

// actual counter
fn process(input: &str) -> usize {
    let mut pos = 0usize;
    let mut last_known = 0usize;
    for c in input.chars() {
        // index
        let pat_idx = PATTERN.find(c).unwrap();
        if pat_idx < last_known {
            pos += 5 - last_known + pat_idx + 1;
        } else if pat_idx == last_known {
            pos += 6 - pat_idx + last_known;
        } else {
            pos += pat_idx - last_known;
        }
        last_known = pat_idx;
    }

    pos
}

pub fn part1(input: &str) -> String {
    let clean = input.trim_end();

    process(clean).to_string()
}

pub fn part2(input: &str) -> String {
    let clean = input.trim_end();

    let sorted: String = PATTERN_REVERSE
        .chars()
        .flat_map(|c| clean.chars().filter(move |&x| x == c))
        .collect();

    process(&sorted).to_string()
}

examples! {
    part1 {
        "obbvb" => "16",
        "roygbv" => "11",
        "vbgyor" => "30",
        "vvvvvv" => "35",
    }
    part2 {
        "rybryb" => "32",
        "vrvbvg" => "33",
        "groovyyoyo" => "55",
        "roygbvroygbvroygbv" => "103",
    }
}
