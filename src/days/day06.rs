use std::collections::{HashMap, HashSet};

const EXAMPLE_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

fn filter_lowest_counts<'a>(
    mut map: HashMap<&'a str, HashSet<&'a str>>,
) -> HashMap<&'a str, HashSet<&'a str>> {
    // get the outer cells
    let removed: Vec<&str> = map
        .extract_if(|_, set| set.len() < 4)
        .map(|(key, _)| key)
        .collect();

    //  for every outside cell, remove it from the remaining sets as well
    for set in map.values_mut() {
        for key in &removed {
            set.remove(key);
        }
    }

    map
}

pub fn part1(_data: &str) -> i32 {
    let lines = _data.lines();
    let mut connection_map: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in lines {
        // we get each digit and SOME of their connections
        // eg cell: 5, connections: ["7", "6", "2"]
        let (cell, connections) = line.split_once("-").unwrap();

        // we want a map of every digit, and for each of the digits all their connections
        for connection in connections.split(",") {
            connection_map.entry(connection).or_default().insert(cell);
        }

        // forward direction: `cell` gets all its neighbors added to its set
        connection_map
            .entry(cell)
            .or_default()
            .extend(connections.split(","));
    }

    while connection_map.len() > 1 {
        connection_map = filter_lowest_counts(connection_map);
    }

    connection_map.into_keys().collect::<Vec<&str>>()[0]
        .parse()
        .unwrap()
}

pub fn part2(_data: &str) -> i32 {
    0
}
