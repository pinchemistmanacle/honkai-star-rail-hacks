//! honkai-star-rail-hacks weights table (build he39-5fda4d).

pub const BUILD: &str = "he39-5fda4d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 6),
    ("utils", 3),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-he39-5fda4d
