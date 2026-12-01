// Days are auto-registered by build.rs; create new ones with `cargo run -- new <day>`.
pub type Solver = fn(&str) -> String;

include!(concat!(env!("OUT_DIR"), "/days.rs"));
