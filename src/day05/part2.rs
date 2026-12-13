use std::collections::{HashSet, VecDeque};

use super::part1::Button;

const LIMIT: u32 = 9999;

pub fn solve(input: &str) -> u32 {
    let options: Vec<Button> = input.split(" ").map(Button::from).collect();
    let mut closed: HashSet<u32> = HashSet::new();
    let mut open: VecDeque<u32> = VecDeque::new();
    open.push_back(0);

    while let Some(next) = open.pop_front() {
        options.iter().map(|o| o.apply(next)).for_each(|next| {
            if next > LIMIT || !closed.insert(next) {
                return;
            }
            open.push_back(next);
        });
    }
    closed.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;

    #[test]
    fn solve_day_05() {
        let input = read_string("./src/day05/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(41762945, solution);
    }

    #[test]
    fn sample() {
        assert_eq!(35332647, solve("[9] [*9] [/2] [1->9] [oct] [bksp]"));
    }
}
