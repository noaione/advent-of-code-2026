use std::collections::HashMap;

use crate::util::ints;

fn common(input: &str, reverse: bool) -> Vec<(i64, usize)> {
    let mut counts: Vec<(i64, usize)> = ints(input)
        .into_iter()
        .fold(HashMap::<i64, usize>::new(), |mut acc, num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect();

    counts.sort_by_key(|&(_, v)| v);
    if reverse {
        counts.reverse(); // desc
    }
    counts
}

pub fn part1(input: &str) -> String {
    let counts = common(input, true);
    let high_three: i64 = counts.iter().take(3).map(|(n, _)| n).product();
    high_three.to_string()
}

pub fn part2(input: &str) -> String {
    let counts = common(input, false);
    let high_three: i64 = counts.iter().take(3).map(|(n, _)| n).product();
    high_three.to_string()
}
