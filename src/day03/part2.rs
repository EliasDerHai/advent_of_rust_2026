#![allow(unused_variables, dead_code)]
pub fn solve(input: &str) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::util::file::read_string;
    use super::*;
    use indoc::indoc;

    #[test]
    fn solve_day_03() {
        let input = read_string("./src/day03/input.txt").unwrap();

        let solution = solve(&input);

	    // assert_eq!(0, solution);
        println!("{solution}");
    }


    #[test]
    fn sample() {
        let input = indoc! {"

        "}
        .trim();

        assert_eq!(0, solve(input));
    }
}
