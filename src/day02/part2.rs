use itertools::Itertools;

use crate::day02::part1;

pub fn solve_day_02_part_02(input: &str) -> u32 {
    let s = input
        .trim()
        .chars()
        .sorted_by(|&a, &b| Ord::cmp(&sort(a), &sort(b)))
        .join("");

    part1::solve_day_02_part_01(&s)
}

pub fn sort(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => panic!("illegal input"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;

    #[test]
    fn solve() {
        let input = read_string("./src/day02/input.txt").unwrap();

        let solution = solve_day_02_part_02(&input);

        assert_eq!(5431, solution);
    }

    #[test]
    fn sample() {
        assert_eq!(33, solve_day_02_part_02("vrvbvg"));
        assert_eq!(55, solve_day_02_part_02("groovyyoyo"));
        assert_eq!(103, solve_day_02_part_02("roygbvroygbvroygbv"));
    }
}
