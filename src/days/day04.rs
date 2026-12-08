const EXAMPLE_INPUT: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r

";
// r o y g b v
pub fn part1(_data: &str) -> usize {
    let lines = _data.lines();
    let mut instruction_counter = 0;
    for line in lines {
        let stripped = line.trim_end_matches("?");

        // all wildcards; which we pick, doesnt matter
        if stripped.len() == 0 {
            instruction_counter += 1;
            continue;
        }

        // we want all the original positions for the chars
        // but then we wont care about '?' anymore
        let char_map: Vec<(usize, char)> = stripped
            .chars()
            .enumerate()
            .filter(|c| c.1 != '?')
            .collect();

        for instruction_length in 1..=(stripped.len()) {
            // we're iterating through possible instruction lengths, checking for shorter patterns
            //
            let mut test_string: Vec<char> = vec!['?'; instruction_length];
            let mut is_this_length_ok = true;
            for char in char_map.iter() {
                // looking at (0, 'o'), (3, 'v'), ...
                //
                match test_string[char.0 % instruction_length] {
                    // nothing placed yet; free to insert pattern
                    '?' => {
                        test_string[char.0 % instruction_length] = char.1;
                    }
                    og_char => {
                        if char.1 == og_char {
                            // char we want to insert is already where we want it to be
                            continue;
                        } else {
                            // we found a mismatch; this try is no longer worth pursuing
                            is_this_length_ok = false;
                            break;
                        }
                    }
                }
            }

            if is_this_length_ok {
                instruction_counter += instruction_length;
                break;
            }
        }
    }
    instruction_counter
}

pub fn part2(_data: &str) -> usize {
    let line = _data.replace("\n", "");
    let mut instruction_counter = 0;
    let stripped = line.trim_end_matches("?");

    // all wildcards; which we pick, doesnt matter
    if stripped.len() == 0 {
        return 1;
    }

    // we want all the original positions for the chars
    // but then we wont care about '?' anymore
    let char_map: Vec<(usize, char)> = stripped
        .chars()
        .enumerate()
        .filter(|c| c.1 != '?')
        .collect();

    for instruction_length in 1..=(stripped.len()) {
        // we're iterating through possible instruction lengths, checking for shorter patterns
        //
        let mut test_string: Vec<char> = vec!['?'; instruction_length];
        let mut is_this_length_ok = true;
        for char in char_map.iter() {
            // looking at (0, 'o'), (3, 'v'), ...
            //
            match test_string[char.0 % instruction_length] {
                // nothing placed yet; free to insert pattern
                '?' => {
                    test_string[char.0 % instruction_length] = char.1;
                }
                og_char => {
                    if char.1 == og_char {
                        // char we want to insert is already where we want it to be
                        continue;
                    } else {
                        // we found a mismatch; this try is no longer worth pursuing
                        is_this_length_ok = false;
                        break;
                    }
                }
            }
        }

        if is_this_length_ok {
            instruction_counter += instruction_length;
            break;
        }
    }
    instruction_counter
}
