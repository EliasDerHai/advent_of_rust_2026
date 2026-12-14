use std::collections::HashMap;

use itertools::Itertools;

use crate::{
    day06::part1::parse,
    util::{grid::Direction, point::Point},
};

pub fn solve(input: &str, start_coords: [Point; 3], searched: u32) -> Point {
    let nodes = parse(input);

    let mut positioned: HashMap<u32, Point> = HashMap::new();

    let (any_corner, any_corner_conns) = nodes
        .iter()
        .find(|(_, c)| c.len() == 2)
        .map(|(a, b)| (*a, b.clone()))
        .unwrap();

    let first = any_corner;
    positioned.insert(first, Point::new(0, 0));
    let second = *any_corner_conns.first().unwrap();
    positioned.insert(second, Point::new(1, 0));

    let mut navigation = Navigation::new();
    let mut last_positioned = second;
    let mut next_pos = Point::new(2, 0);

    while let Some(next_id) = find_next(&nodes, &positioned, last_positioned, &next_pos) {
        let occupied = positioned.values().contains(&next_pos);
        if occupied {
            print_map(&positioned);
            panic!("{} is not free", next_pos);
        }

        positioned.insert(next_id, next_pos);
        last_positioned = next_id;

        match FieldKind::classify(&last_positioned, &nodes, &positioned) {
            FieldKind::Corner => navigation.turn(),
            FieldKind::Edge => (),
            FieldKind::Surrounded => panic!("not supposed to happen"),
        }
        next_pos = *positioned.get(&last_positioned).unwrap() + navigation.heading;
    }

    // translation & offset
    let [a, b, c] = start_coords;
    let ab = b - a;
    let bc = c - b;
    let ca = a - c;
    let translation = [
        |x: i32, y: i32| (x, y),
        |x: i32, y: i32| (x, -y),
        |x: i32, y: i32| (-x, y),
        |x: i32, y: i32| (-x, -y),
        |x: i32, y: i32| (y, x),
        |x: i32, y: i32| (-y, x),
        |x: i32, y: i32| (y, -x),
        |x: i32, y: i32| (-y, -x),
    ]
    .iter()
    .find(|f| {
        let a1 = positioned
            .get(&1)
            .map(|p| Point::from(f(p.x, p.y)))
            .unwrap();
        let b1 = positioned
            .get(&2)
            .map(|p| Point::from(f(p.x, p.y)))
            .unwrap();
        let c1 = positioned
            .get(&3)
            .map(|p| Point::from(f(p.x, p.y)))
            .unwrap();
        ab == b1 - a1 && bc == c1 - b1 && ca == a1 - c1
    })
    .expect("no translation can be found");

    let a1 = positioned
        .get(&1)
        .map(|p| Point::from(translation(p.x, p.y)))
        .unwrap();
    let offset = a - a1;

    positioned
        .get(&searched)
        .map(|p| translation(p.x, p.y))
        .map(Point::from)
        .map(|p| p + offset)
        .unwrap()
}

fn find_next(
    nodes: &HashMap<u32, Vec<u32>>,
    positioned: &HashMap<u32, Point>,
    last_positioned: u32,
    next_pos: &Point,
) -> Option<u32> {
    nodes
        .get(&last_positioned)
        .unwrap()
        .iter()
        .filter(|&x| {
            !positioned.contains_key(x)
                && FieldKind::classify(x, nodes, positioned) != FieldKind::Surrounded
        })
        .find(|x| {
            let expected = next_pos.neighbors();
            let neighbors = nodes.get(x).unwrap();
            neighbors
                .iter()
                .flat_map(|neigbor| positioned.get(neigbor))
                .all(|positioned_neighbor| expected.iter().any(|p| p == positioned_neighbor))
        })
        .copied()
}

fn print_map(positioned: &HashMap<u32, Point>) {
    let width = positioned.len().isqrt() as i32;
    println!("here comes the {width}x{width} grid:");
    println!();
    let x_min = positioned.values().map(|p| p.x).min().unwrap();
    let y_min = positioned.values().map(|p| p.y).min().unwrap();
    let x_max = positioned.values().map(|p| p.x).max().unwrap();
    let y_max = positioned.values().map(|p| p.y).max().unwrap();

    for y in y_min..y_max + 1 {
        for x in x_min..x_max + 1 {
            if let Some((&id, &_)) = positioned
                .iter()
                .find(|(_, value)| **value == Point::new(x, y))
            {
                print!("{:>5}", id)
            } else {
                print!("     ")
            }
        }
        println!();
        println!();
    }
}

#[derive(Debug, PartialEq, Eq)]
enum FieldKind {
    Corner,
    Edge,
    Surrounded,
}

impl FieldKind {
    fn classify(id: &u32, nodes: &HashMap<u32, Vec<u32>>, placed: &HashMap<u32, Point>) -> Self {
        match nodes
            .get(id)
            .unwrap()
            .iter()
            .filter(|x| !placed.contains_key(x))
            .count()
        {
            2 => FieldKind::Edge,
            1 => FieldKind::Corner,
            // last piece is an island (we can treat it as a corner)
            0 => FieldKind::Corner,
            _ => FieldKind::Surrounded,
        }
    }
}

struct Navigation {
    preferences: [Direction; 4],
    heading: Direction,
}

impl Navigation {
    fn new() -> Self {
        let preferences = [Direction::E, Direction::S, Direction::W, Direction::N];
        Self {
            preferences,
            heading: preferences[0],
        }
    }

    fn turn(&mut self) {
        let curr_idx = self
            .preferences
            .iter()
            .position(|&x| x == self.heading)
            .unwrap();
        self.heading = self.preferences[(curr_idx + 1) % 4];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn solve_day_06() {
        let input = read_string("./src/day06/input.txt").unwrap();

        let given = [
            Point::from((47, 30)),
            Point::from((29, 59)),
            Point::from((56, 35)),
        ];
        let solution = solve(&input, given, 2026);

        assert_eq!(Point::new(33, 42), solution);
    }

    #[test]
    fn turn() {
        let mut n = Navigation::new();
        assert_eq!(n.heading, Direction::E);
        n.turn();
        assert_eq!(n.heading, Direction::S);
        n.turn();
        assert_eq!(n.heading, Direction::W);
        n.turn();
        assert_eq!(n.heading, Direction::N);
        n.turn();
        assert_eq!(n.heading, Direction::E);
    }

    #[test]
    fn sample() {
        let input = indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "}
        .trim();

        let given = [
            Point::from((11, 20)),
            Point::from((10, 22)),
            Point::from((12, 20)),
        ];
        assert_eq!(Point::from((12, 22)), solve(input, given, 7));
    }
}
