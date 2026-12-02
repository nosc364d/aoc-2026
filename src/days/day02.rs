const EXAMPLE_INPUT: &str = "vvvvvv";

pub fn part1(_data: &str) -> i32 {
    let list: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_index = 0;
    let mut distance_count = 0;

    for char in _data.chars() {
        if !list.contains(&char) {
            break;
        }

        current_index += 1;
        while char != list[current_index % 6] {
            current_index += 1;
            distance_count += 1
        }
        distance_count += 1
    }

    println!("{distance_count}");

    distance_count
}

pub fn part2(_data: &str) -> i32 {
    0
}
