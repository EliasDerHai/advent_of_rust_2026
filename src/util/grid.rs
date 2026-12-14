use std::collections::HashMap;
use std::collections::hash_map::IntoIter;

use crate::util::point::Point;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Direction {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

#[derive(Debug, PartialEq, Default)]
pub struct Grid<T> {
    width: u32,
    height: u32,
    map: HashMap<Point, T>,
}

impl From<&str> for Grid<char> {
    fn from(value: &str) -> Self {
        let value = value.trim();
        let map: HashMap<Point, char> = value
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars().enumerate().map(move |(x, c)| {
                    let p = Point::new(x as i32, y as i32);
                    (p, c)
                })
            })
            .collect();
        Grid {
            map,
            height: value.lines().count() as u32,
            width: value.lines().next().map(|l| l.len() as u32).unwrap_or(0),
        }
    }
}

impl<T> IntoIterator for Grid<T> {
    type Item = (Point, T);
    type IntoIter = IntoIter<Point, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.map.into_iter()
    }
}

impl<T> Grid<T> {
    pub fn new(map: HashMap<Point, T>) -> Self {
        let mut width = 0u32;
        let mut height = 0u32;

        for p in map.keys() {
            width = width.max(p.x as u32 + 1);
            height = height.max(p.y as u32 + 1);
        }

        Grid { map, width, height }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&Point, &T)> {
        self.map.iter()
    }

    pub fn row(&self, y: u32) -> impl Iterator<Item = (Point, &T)> {
        (0i32..self.width() as i32).flat_map(move |x| {
            let p = Point::new(x, y as i32);
            self.get(&p).map(|v| (p, v))
        })
    }

    pub fn col(&self, x: u32) -> impl Iterator<Item = (Point, &T)> {
        (0i32..self.height() as i32).flat_map(move |y| {
            let p = Point::new(x as i32, y);
            self.get(&p).map(|v| (p, v))
        })
    }

    pub fn row_after(&self, y: u32, after_x: u32) -> impl Iterator<Item = (Point, &T)> {
        (after_x as i32 + 1..self.width() as i32).flat_map(move |x| {
            let p = Point::new(x, y as i32);
            self.get(&p).map(|v| (p, v))
        })
    }

    pub fn col_after(&self, x: u32, after_y: u32) -> impl Iterator<Item = (Point, &T)> {
        (after_y as i32 + 1..self.height() as i32).flat_map(move |y| {
            let p = Point::new(x as i32, y);
            self.get(&p).map(|v| (p, v))
        })
    }

    pub fn get(&self, p: &Point) -> Option<&T> {
        self.map.get(p)
    }

    pub fn get_x_y(&self, x: u32, y: u32) -> Option<&T> {
        let p = Point::new(x as i32, y as i32);
        self.map.get(&p)
    }

    pub fn set(&mut self, p: Point, value: T) {
        self.width = self.width.max(p.x as u32);
        self.height = self.height.max(p.y as u32);
        self.map.insert(p, value);
    }

    pub fn neighbors(&self, p: &Point) -> impl Iterator<Item = (Point, &T)> {
        [p.left(), p.right(), p.up(), p.down()]
            .into_iter()
            .map(|n| (n, self.get(&n)))
            .filter_map(|(n, c)| c.map(|inner_c| (n, inner_c)))
    }

    pub fn idx(&self, p: &Point) -> u32 {
        p.x as u32 + p.y as u32 * self.width
    }

    pub fn scan(&self) -> impl Iterator<Item = ((Point, &T), (Point, &T))> {
        self.map.iter().flat_map(|(p1, v1)| {
            self.map
                .iter()
                .filter(|(p2, _)| self.idx(p1) < self.idx(p2))
                .map(move |(p2, v2)| ((*p1, v1), (*p2, v2)))
        })
    }

    pub fn map<F, U>(self, mut map_fn: F) -> Grid<U>
    where
        F: FnMut(T) -> U,
    {
        let width = self.width;
        let height = self.height;
        let next: HashMap<Point, U> = self.into_iter().map(|(p, t)| (p, map_fn(t))).collect();

        Grid {
            map: next,
            width,
            height,
        }
    }

    pub fn filter_map<F, U>(self, mut map_fn: F) -> Grid<U>
    where
        F: FnMut(T) -> Option<U>,
    {
        let mut width = 0u32;
        let mut height = 0u32;

        let next: HashMap<Point, U> = self
            .into_iter()
            .filter_map(|(p, t)| {
                width = width.max(p.x as u32 + 1);
                height = height.max(p.y as u32 + 1);
                map_fn(t).map(|u| (p, u))
            })
            .collect();

        Grid {
            map: next,
            width,
            height,
        }
    }

    pub fn remove(&mut self, p: &Point) -> Option<T> {
        self.map.remove(p)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_map() {
        let chars = "
012
345
678"
        .trim();
        let original: Grid<char> = Grid::from(chars);
        let numeric: Grid<u8> = original.map(|v| v.to_string().parse::<u8>().unwrap());
        assert_eq!(36u8, numeric.map.values().sum::<u8>());
    }
}
