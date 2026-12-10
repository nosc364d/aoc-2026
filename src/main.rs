// src/main.rs
use aoc2026::{days, utils::input};

fn main() {
    let day = std::env::args()
        .nth(1)
        .expect("usage: aoc2026 <day, e.g. 01>");
    let data = input::read(&day);
    match day.as_str() {
        "01" => println!(
            "{} / {}",
            days::day01::part1(&data),
            days::day01::part2(&data)
        ),
        "02" => println!(
            "{} / {}",
            days::day02::part1(&data),
            days::day02::part2(&data)
        ),
        "03" => println!(
            "{} / {}",
            days::day03::part1(&data),
            days::day03::part2(&data)
        ),
        "04" => println!(
            "{} / {}",
            days::day04::part1(&data),
            days::day04::part2(&data)
        ),

        "06" => println!(
            "{} / {}",
            days::day06::part1(&data),
            days::day06::part2(&data)
        ),
        _ => eprintln!("day {day} not implemented"),
    }
}
