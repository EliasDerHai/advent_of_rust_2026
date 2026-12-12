use std::{char, collections::HashMap};

pub fn solve(input: &str) -> u32 {
    input.lines().map(|l| solve_line(l.trim())).sum()
}

fn solve_line(input: &str) -> u32 {
    let mut slots = 1;

    loop {
        if slots >= input.len() {
            break;
        }
        if !can_be_solve_with(slots, input) {
            slots += 1
        } else {
            break;
        }
    }

    slots as u32
}

fn can_be_solve_with(slots: usize, input: &str) -> bool {
    let mut locked_in: HashMap<usize, char> = HashMap::new();

    for (i, expected) in input.chars().enumerate() {
        if expected == '?' {
            continue;
        }
        let idx = i % slots;
        match locked_in.get(&idx) {
            Some(current) => {
                if expected != *current {
                    return false;
                }
            }
            None => {
                locked_in.insert(idx, expected);
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn solve_day_04() {
        let input = read_string("./src/day04/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(7835, solution);
    }

    #[test]
    fn simple() {
        assert_eq!(3, solve_line("rgbrgbrgbr"));
        assert_eq!(2, solve_line("rg"));
        assert_eq!(2, solve_line("rgrgrg"));
        assert_eq!(6, solve_line("abcdef"));
        assert_eq!(1, solve_line("aaaaaaaaaa"));
        assert_eq!(5, solve_line("aaaab"));
        assert_eq!(1, solve_line("???"));
        assert_eq!(1, solve_line("??b?????"));
        assert_eq!(5, solve_line("o??v???y"));
    }

    #[test]
    fn sample() {
        let input = indoc! {"
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
        "}
        .trim();

        let mapped: Vec<u32> = input.lines().map(|l| solve_line(l.trim())).collect();

        assert_eq!(vec![3, 2, 5, 4, 1, 1], mapped);
    }
}
