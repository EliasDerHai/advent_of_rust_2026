use itertools::Itertools;

pub fn solve(input: &str) -> usize {
    input.lines().map(|l| solve_line(l.trim())).sum()
}

fn solve_line(input: &str) -> usize {
    (1..input.len())
        .find(|slots| can_be_solve_with(*slots, input))
        .unwrap_or(input.len())
}

fn can_be_solve_with(slots: usize, input: &str) -> bool {
    (0..slots).all(|slot| {
        input
            .chars()
            .enumerate()
            .filter(|(i, c)| i % slots == slot && c != &'?')
            .map(|(_, c)| c)
            .all_equal()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;

    #[test]
    fn solve_day_04() {
        let input = read_string("./src/day04/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(7835, solution);
    }

    #[test]
    fn sample() {
        let assert =
            |expected: usize, input: &str| assert_eq!(expected, solve_line(input), "{input}");

        assert(3, "rgbrgbrgbr");
        assert(2, "rg");
        assert(2, "rgrgrg");
        assert(6, "abcdef");
        assert(1, "aaaaaaaaaa");
        assert(5, "aaaab");
        assert(1, "???");
        assert(1, "??b?????");
        assert(5, "o??v???y");
        assert(2, "?rv");
        assert(5, "o??v???y");
        assert(4, "??bg?v??");
        assert(1, "??b?????");
        assert(1, "???");
    }
}
