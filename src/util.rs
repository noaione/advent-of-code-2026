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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(parse_lines::<i32>("1\n-2\n").collect::<Vec<_>>(), [1, -2]);
        assert_eq!(blocks("a\nb\n\nc").collect::<Vec<_>>(), ["a\nb", "c"]);
        assert_eq!(grid("ab\ncd")[1][0], b'c');
        assert_eq!(ints("x=1, y=-23;4").collect::<Vec<_>>(), [1, -23, 4]);
        assert_eq!(ints("-").count(), 0);
    }
}
