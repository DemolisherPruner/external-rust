//! external-rust weights table (build 7nmt-1c615c).

pub const BUILD: &str = "7nmt-1c615c";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 2),
    ("misc", 3),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// wrwj-b8f4
