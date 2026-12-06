#![allow(unused_variables, dead_code)]

use std::collections::HashMap;

use itertools::Itertools;

pub fn solve_day_01_part_01(input: &str) -> u32 {
    let mut counts: HashMap<u32, u32> = HashMap::new();

    input.split("\n").flat_map(str::parse::<u32>).for_each(|n| {
        if let Some(x) = counts.get_mut(&n) {
            *x += 1;
        } else {
            counts.insert(n, 0);
        }
    });

    counts
        .iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .map(|t| t.0)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn should_solve_day_01_part_01() {
        let input = read_string("./src/day01/input.txt").unwrap();

        let solution = solve_day_01_part_01(&input);

        assert_eq!(145344468, solution);
    }

    #[test]
    fn should_solve_day_01_part_01_sample() {
        let input = indoc! {"
            57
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
            76
        "}
        .trim();

        assert_eq!(186276, solve_day_01_part_01(input));
    }
}
