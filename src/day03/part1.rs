use crate::util::grid::Grid;

pub fn solve(input: &str) -> u32 {
    let grid = Grid::from(input).filter_map(|c| match c {
        '#' => Some(()),
        _ => None,
    });

    let mut count = 0;
    grid.iter().for_each(|(&p, _)| {
        let x = p.x as u32;
        let y = p.y as u32;

        grid.row_after(y, x).map(|s| s.0).for_each(|r| {
            let dist = (r.x - p.x) as u32;
            if grid.get_x_y(x, y + dist).is_some() && grid.get_x_y(x + dist, y + dist).is_some() {
                count += 1;
            }
        });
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

        assert_eq!(334, solution);
    }

    #[test]
    fn sample() {
        let input = indoc! {"
            #...#
            .....
            .....
            .....
            #...#
        "}
        .trim();

        assert_eq!(1, solve(input));

        let input = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "}
        .trim();

        assert_eq!(5, solve(input));
    }
}
