const EXAMPLE_INPUT: &str = "rybryb";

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
    // we sort by position
    //                        r  v  b  g  y  o
    let mut count_of_steps = [0, 0, 0, 0, 0, 0];

    for char in _data.chars() {
        match char {
            'r' => count_of_steps[0] += 1,
            'v' => count_of_steps[1] += 1,
            'b' => count_of_steps[2] += 1,
            'g' => count_of_steps[3] += 1,
            'y' => count_of_steps[4] += 1,
            'o' => count_of_steps[5] += 1,
            _ => {}
        }
    }

    let mut offset = 0;
    let mut tmp = 0;

    count_of_steps.iter().fold(0, |acc, e| {
        match e {
            0 => {
                tmp = 0;
                offset += 1
            }
            e => {
                tmp = 6 * e - offset;
                offset = 1
            }
        }
        acc + tmp
    })
}
