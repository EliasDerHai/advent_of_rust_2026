use crate::util::{grid::Grid, point::Point};

pub fn solve(input: &str) -> u32 {
    let grid = Grid::from(input).filter_map(|c| match c {
        '#' => Some(()),
        _ => None,
    });

    grid.scan()
        .filter(|((p1, _), (p2, _))| {
            let dx = p2.x - p1.x;
            let dy = p2.y - p1.y;
            // optimization otherwise we have to devide by 2
            if dx <= 0 || dy < 0 {
                return false;
            }

            let p3 = Point::new(p1.x - dy, p1.y + dx);
            let p4 = Point::new(p3.x + dx, p3.y + dy);

            grid.get(&p3).is_some() && grid.get(&p4).is_some()
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn solve_day_03() {
        let input = read_string("./src/day03/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(1620, solution);
    }

    #[test]
    fn sample() {
        let input = indoc! {"
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        "}
        .trim();

        assert_eq!(1, solve(input));
    }
}
