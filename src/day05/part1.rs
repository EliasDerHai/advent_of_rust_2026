use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Back,
}

impl Button {
    fn apply(self, curr: u32) -> u32 {
        match self {
            Button::Append(value) if curr == 0 => value,
            Button::Append(value) => {
                let digits = value.ilog10() + 1;
                //println!("{value} ({digits}) -> {}", curr * 10u32.pow(digits));
                curr * 10u32.pow(digits) + value
            }
            Button::Multiply(_) if curr == 0 => 0,
            Button::Multiply(value) => curr * value,
            Button::Divide(value) => curr / value,
            Button::Replace(a, b) => curr
                .to_string()
                .replace(a.to_string().as_str(), b.to_string().as_str())
                .parse()
                .unwrap(),
            Button::Oct => format!("{:o}", curr).parse().unwrap(),
            Button::Back => {
                let s = curr.to_string();
                if s.len() <= 1 {
                    return 0;
                }
                (s[..s.len() - 1]).parse().unwrap()
            }
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let value = value.trim();
        match &value[1..value.len() - 1] {
            "oct" => Button::Oct,
            "bksp" => Button::Back,
            value if value.starts_with("*") => Button::Multiply(value[1..].parse().unwrap()),
            value if value.starts_with("/") => Button::Divide(value[1..].parse().unwrap()),
            value if value.contains("->") => {
                if let Some((a, b)) = value.split_once("->") {
                    Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                } else {
                    panic!()
                }
            }
            value => Button::Append(value.parse().unwrap()),
        }
    }
}

pub fn solve(input: &str) -> u32 {
    let options: Vec<Button> = input.split(" ").map(Button::from).collect();

    let mut solutions: HashSet<u32> = HashSet::new();

    for o1 in &options {
        for o2 in &options {
            for o3 in &options {
                solutions.insert([o1, o2, o3].iter().fold(0, |curr, b| b.apply(curr)));
            }
        }
    }

    solutions.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;

    #[test]
    fn solve_day_05() {
        let input = read_string("./src/day05/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(21660, solution);
    }

    #[test]
    fn sample() {
        assert_eq!(33, Button::Append(3).apply(3));
        assert_eq!(173, Button::Oct.apply(123));
        assert_eq!(12, Button::Back.apply(123));
        assert_eq!(808, Button::Replace(1, 8).apply(101));
        assert_eq!(16, Button::Divide(7).apply(118));

        assert_eq!(4268, solve("[9] [*9] [/2] [1->9] [oct] [bksp]"));
    }
}
