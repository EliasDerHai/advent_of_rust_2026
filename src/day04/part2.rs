pub fn solve(input: &str) -> usize {
    super::part1::solve(&input.replace('\n', ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;

    #[test]
    fn solve_day_04() {
        let input = read_string("./src/day04/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(1832, solution);
    }
}
