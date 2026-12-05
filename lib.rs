//! honkai-star-rail-hacks weights table (build he39-5fda4d).

pub const BUILD: &str = "he39-5fda4d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 6),
    ("misc", 9),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-he39-5fda4d
