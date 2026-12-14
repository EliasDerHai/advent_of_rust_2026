use std::collections::HashMap;

pub fn solve(input: &str) -> u32 {
    find_center(parse(input))
}

pub fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    input
        .lines()
        .map(|line| {
            let (v, b) = line.trim().split_once("-").unwrap();
            (
                v.parse().unwrap(),
                b.split(",").map(|el| el.parse().unwrap()),
            )
        })
        .flat_map(|(key, value)| {
            value
                .into_iter()
                .flat_map(move |conn| [(key, conn), (conn, key)])
        })
        .fold(HashMap::new(), |mut acc, (a, b)| {
            acc.entry(a).or_default().push(b);
            acc
        })
}

pub fn find_center(mut nodes: HashMap<u32, Vec<u32>>) -> u32 {
    while nodes.len() > 1 {
        let edge: Vec<u32> = nodes
            .iter()
            .filter(|(_, v)| v.len() < 4)
            .map(|(k, _)| *k)
            .collect();

        edge.into_iter().for_each(|edge_node| {
            if let Some(edge_conns) = nodes.remove(&edge_node) {
                edge_conns.iter().for_each(|edge_conn| {
                    nodes
                        .entry(*edge_conn)
                        .and_modify(|v| v.retain(|v| *v != edge_node));
                });
            }
        });
    }

    nodes.into_keys().next().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::file::read_string;
    use indoc::indoc;

    #[test]
    fn solve_day_06() {
        let input = read_string("./src/day06/input.txt").unwrap();

        let solution = solve(&input);

        assert_eq!(922, solution);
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

        assert_eq!(6, solve(input));
    }
}
