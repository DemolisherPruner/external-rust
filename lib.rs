//! external-rust weights table (build 7nmt-1c615c).

pub const BUILD: &str = "7nmt-1c615c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 6),
    ("utils", 1),
    ("misc", 1),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zehr-f026
