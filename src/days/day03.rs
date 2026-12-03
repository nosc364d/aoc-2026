fn verify_line(line: &str, left_index: usize, right_index: usize) -> bool {
    let result: Vec<usize> = line.match_indices("#").map(|(index, _)| index).collect();

    match result.iter().find(|&x| x == &left_index) {
        None => return false,
        Some(_) => result.iter().find(|&x| x == &right_index).is_some(),
    }
}

pub fn part1(_data: &str) -> i32 {
    let lines: Vec<&str> = _data.lines().collect();
    let mut square_counter = 0;
    for (line_index, line) in lines.iter().enumerate() {
        let corners: Vec<usize> = line.match_indices('#').map(|(i, _)| i).collect();

        for (number_of_corner, corner) in corners.iter().enumerate() {
            // dont need to check last one against others in row
            if number_of_corner == corners.len() {
                continue;
            }

            let mut corners_to_be_checked = 1;
            while corners_to_be_checked < corners.len() {
                match corners.get(number_of_corner + corners_to_be_checked) {
                    None => break,
                    Some(next_corner) => {
                        let size = next_corner - corner;
                        if let Some(other) = lines.get(line_index + size) {
                            if verify_line(other, *corner, *next_corner) {
                                square_counter += 1;
                            }
                        }
                    }
                }
                corners_to_be_checked += 1;
            }
        }
    }
    square_counter
}

pub fn part2(_data: &str) -> i32 {
    0
}
