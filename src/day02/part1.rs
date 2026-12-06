use itertools::Itertools;

pub fn solve_day_02_part_01(input: &str) -> u32 {
    format!("r{}", input)
        .trim()
        .chars()
        .tuple_windows()
        .map(|(a, b)| dist(a, b))
        .sum()
}

fn dist(from: char, to: char) -> u32 {
    let from = pos(from);
    let to = pos(to);

    if from < to { to - from } else { to + 6 - from }
}

pub fn pos(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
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

        let solution = solve_day_02_part_01(&input);

        assert_eq!(3270, solution);
    }

    #[test]
    fn sample() {
        assert_eq!(16, solve_day_02_part_01("obbvb"));
        assert_eq!(11, solve_day_02_part_01("roygbv"));
        assert_eq!(30, solve_day_02_part_01("vbgyor"));
        assert_eq!(35, solve_day_02_part_01("vvvvvv"));
    }

    #[test]
    fn dist_calc() {
        assert_eq!(6, dist('o', 'o'));
        assert_eq!(5, dist('o', 'r'));
        assert_eq!(1, dist('r', 'o'));
        assert_eq!(1, dist('v', 'r'));
        assert_eq!(5, dist('v', 'b'));
    }
}
