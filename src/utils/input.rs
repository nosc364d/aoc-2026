use std::fs;

pub fn read(day: &str) -> String {
    let path = format!("{}/inputs/day{day}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("can't read {path}: {e}"))
}
