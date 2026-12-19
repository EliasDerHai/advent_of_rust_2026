use crate::util::point::Point;

enum Instruction {
    At {
        id: String,
        at: Point,
    },
    From {
        from: String,
        dist: Point,
        other: String,
    },
    Between {
        who: String,
        a: String,
        b: String,
    },
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let parse = |v: &str| v.parse::<i32>().unwrap();
        if value.contains("at") {
            let (id, pos) = value.split_once(" is at ").unwrap();
            let (x, y) = pos.split_once(",").unwrap();
            return Instruction::At {
                id: id.to_string(),
                at: Point::new(parse(x), parse(y)),
            };
        }
        if value.contains("from") {
            let (id, rest) = value.split_once(" is ").unwrap();
            let (dist, b) = rest.split_once(" from ").unwrap();
            let (x, y) = dist.split_once(",").unwrap();
            return Instruction::From {
                from: id.to_string(),
                dist: Point::new(parse(x), parse(y)),
                other: b.to_string(),
            };
        }
        if value.contains("between") {
            let (id, rest) = value.split_once(" is between ").unwrap();
            let (a, b) = rest.split_once(" and ").unwrap();
            return Instruction::Between {
                who: id.to_string(),
                a: a.to_string(),
                b: b.to_string(),
            };
        }

        panic!("cannot parse")
    }
}

pub fn solve(input: &str) -> u32 {
    let instructions: Vec<_> = input.trim().lines().map(Instruction::from).collect();

    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn solve_day_07() {
        let input = read_string("./src/day07/input.txt").unwrap();

        let solution = solve(&input);

        // assert_eq!(0, solution);
        println!("{solution}");
    }

    #[test]
    fn sample() {
        let input = indoc! {"
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        "}
        .trim();

        assert_eq!(0, solve(input));
    }
}
