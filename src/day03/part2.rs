use crate::util::{grid::Grid, point::Point};

pub fn solve(input: &str) -> u32 {
    let grid = Grid::from(input).filter_map(|c| match c {
        '#' => Some(()),
        _ => None,
    });

    let mut count = 0;
    let mut found: Vec<[Point; 4]> = Vec::new();
    grid.scan().for_each(|((p1, _), (p2, _))| {
        let dx = p2.x - p1.x;
        let dy = p2.y - p1.y;

        let p3 = Point::new(p1.x - dy, p1.y + dx);
        let p4 = Point::new(p3.x + dx, p3.y + dy);

        if grid.get(&p3).is_some()
            && grid.get(&p4).is_some()
            && !found
                .iter()
                .any(|f| f.contains(&p1) && f.contains(&p2) && f.contains(&p3) && f.contains(&p4))
        {
            count += 1;
            found.push([p1, p2, p3, p4]);
        }
    });

    count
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
