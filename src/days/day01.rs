use std::collections::HashMap;

const EXAMPLE_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

pub fn part1(data: &str) -> i32 {
    let mut occurrences = HashMap::new();

    for line in data.lines() {
        occurrences
            .entry(line)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut sorted: Vec<(&&str, &i32)> = occurrences.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    sorted.truncate(3);

    let sum = sorted
        .iter()
        .map(|entry| entry.0)
        .fold(1, |acc, e| acc * e.parse::<i32>().unwrap());

    sum
}

pub fn part2(data: &str) -> i32 {
    let mut occurrences = HashMap::new();

    for line in data.lines() {
        occurrences
            .entry(line)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut sorted: Vec<(&&str, &i32)> = occurrences.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    (sorted[0].0).parse::<i32>().unwrap()
        * (sorted[1].0).parse::<i32>().unwrap()
        * (sorted[2].0).parse::<i32>().unwrap()
}
