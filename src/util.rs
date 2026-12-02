#![allow(dead_code)]
// Lazy helpers: they return iterators, add `.collect::<Vec<_>>()` when you need a Vec.
use std::{fmt::Debug, str::FromStr};

/// Every line parsed as `T`. Panics on a bad line (puzzle input is trusted).
pub fn parse_lines<T: FromStr>(input: &str) -> impl Iterator<Item = T> + '_
where
    T::Err: Debug,
{
    input.lines().map(|l| l.trim().parse().unwrap())
}

/// Groups separated by blank lines.
pub fn blocks(input: &str) -> impl Iterator<Item = &str> {
    input.split("\n\n")
}

/// All integers (with optional leading `-`) found anywhere in the text.
pub fn ints(input: &str) -> impl Iterator<Item = i64> + '_ {
    let b = input.as_bytes();
    let mut i = 0;
    std::iter::from_fn(move || {
        while i < b.len() {
            let start = i;
            if b[i] == b'-' && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            if b[i].is_ascii_digit() {
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
                return Some(input[start..i].parse().unwrap());
            }
            i += 1;
        }
        None
    })
}

/// Lines as a grid of bytes: `grid[row][col]` (needs random access, so not lazy).
pub fn grid(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|l| l.bytes().collect()).collect()
}

/// Strips the common indent and the blank first/last lines, so example inputs can be indented in the source.
pub fn dedent(s: &str) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    let body: Vec<&str> = lines
        .iter()
        .map(|l| l.get(indent..).unwrap_or(""))
        .collect();
    body.join("\n").trim_matches('\n').to_string()
}

/// Example cases as tests: `examples! { part1 { "in" => "out", .. } part2 { .. } }`, run with `cargo test dayNN`.
macro_rules! examples {
    ($($part:ident { $($input:expr => $want:expr),* $(,)? })*) => {
        #[cfg(test)]
        mod examples {
            $(#[test]
            fn $part() {
                $(assert_eq!(super::$part(&$crate::util::dedent($input)), $want, "input: {}", $input);)*
            })*
        }
    };
}
pub(crate) use examples;
