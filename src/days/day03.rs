const EXAMPLE_INPUT: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";

struct Point(usize, usize);

fn verify_line(line: &str, left_index: usize, right_index: usize) -> bool {
    let result: Vec<usize> = line.match_indices("#").map(|(index, _)| index).collect();

    match result.iter().find(|&x| x == &left_index) {
        None => return false,
        Some(_) => result.iter().find(|&x| x == &right_index).is_some(),
    }
}

fn verify_point(lines: &[&str], point: Point) -> bool {
    match lines.get(point.1) {
        // line doesnt exist; abort immediately
        None => return false,
        // line does exist: is # in expected place? if yes, check second point as well
        Some(line) => match line.chars().nth(point.0) {
            Some('#') => return true,
            _ => false,
        },
    }
}

fn verify_existence(lines: &[&str], first: Point, second: Point) -> bool {
    verify_point(lines, first) && verify_point(lines, second)
}

fn scan_verticals(grid_width: usize, lines: &[&str], current_pos: Point) -> i32 {
    // we gotta scan our initial find in grid-width amount of steps to the right and left

    let mut square_counter = 0;
    for y in 0..(grid_width) {
        match lines.get(current_pos.1 + y) {
            None => continue,
            Some(line) => {
                let found: Vec<usize> = line.match_indices("#").map(|(index, _)| index).collect();
                for new_index in found {
                    if new_index <= current_pos.0 {
                        continue;
                    }

                    let first: Point = Point(
                        current_pos.0 - y,
                        current_pos.1 + (new_index - current_pos.0),
                    );
                    let second: Point = Point(
                        new_index - y,
                        current_pos.1 + y + (new_index - current_pos.0),
                    );
                    if verify_existence(lines, first, second) {
                        square_counter += 1
                    }
                }
            }
        }
    }
    square_counter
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
    let lines: Vec<&str> = _data.lines().collect();
    let mut square_counter = 0;

    let grid_width = lines[0].len();
    for (line_index, line) in lines.iter().enumerate() {
        let corners: Vec<usize> = line.match_indices('#').map(|(i, _)| i).collect();

        for corner in corners {
            // skip last corner
            if corner == (grid_width - 1) {
                continue;
            }
            square_counter += scan_verticals(grid_width, &lines, Point(corner, line_index));
        }
    }
    square_counter
}
