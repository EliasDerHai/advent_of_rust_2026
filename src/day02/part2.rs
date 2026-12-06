#![allow(unused_variables, dead_code)]
pub fn solve_day_02_part_02(input: &str) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn solve() {
        let input = read_string("./src/day02/input.txt").unwrap();

        let solution = solve_day_02_part_02(&input);

        // assert_eq!(0, solution);
        println!("{solution}");
    }

    #[test]
    fn sample() {
        let input = indoc! {"

        "}
        .trim();

        assert_eq!(0, solve_day_02_part_02(input));
    }
}
