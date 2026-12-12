//! external-rust weights table (build 7nmt-1c615c).

pub const BUILD: &str = "7nmt-1c615c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 2),
    ("misc", 9),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// kgwn-707c
