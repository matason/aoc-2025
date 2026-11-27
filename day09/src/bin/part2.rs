use std::{collections::HashMap, hash::Hash};

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Debug)]
struct Rectangle {
    top_left: Point,
    bottom_right: Point,
}

impl Rectangle {
    fn new(p: Point, q: Point) -> Self {
        Self {
            top_left: Point {
                x: p.x.min(q.x),
                y: p.y.min(q.y),
            },
            bottom_right: Point {
                x: p.x.max(q.x),
                y: p.y.max(q.y),
            },
        }
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Edge {
    a: Point,
    b: Point,
}

impl Edge {
    fn new(p: Point, q: Point) -> Self {
        Self {
            a: Point {
                x: p.x.min(q.x),
                y: p.y.min(q.y),
            },
            b: Point {
                x: p.x.max(q.x),
                y: p.y.max(q.y),
            },
        }
    }
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> i64 {
    let corners: Vec<Point> = input
        .lines()
        .map(|line| {
            let coordinates: Vec<&str> = line.split(",").collect();

            Point {
                x: coordinates[0].parse().unwrap(),
                y: coordinates[1].parse().unwrap(),
            }
        })
        .collect();

    let mut rectangles: HashMap<(Point, Point), (Rectangle, i64)> = HashMap::new();
    let mut edges: Vec<Edge> = Vec::new();

    for p in corners.iter() {
        for q in corners.iter() {
            if p == q {
                continue;
            }

            if p.x == q.x || p.y == q.y {
                if edges.contains(&Edge { a: *p, b: *q }) == false
                    && edges.contains(&Edge { a: *q, b: *p }) == false
                {
                    edges.push(Edge::new(*p, *q));
                }
            } else {
                if rectangles.contains_key(&(*p, *q)) == false
                    && rectangles.contains_key(&(*q, *p)) == false
                {
                    rectangles.insert(
                        (*p, *q),
                        (
                            Rectangle::new(*p, *q),
                            (i64::abs_diff(p.x, q.x) + 1) as i64
                                * (i64::abs_diff(p.y, q.y) + 1) as i64,
                        ),
                    );
                }
            }
        }
    }

    let mut sorted: Vec<_> = rectangles.iter().collect();
    sorted.sort_by(|(_, (_, a)), (_, (_, b))| b.cmp(a));

    let largest = sorted
        .iter()
        .find(|(_, (rectangle, _))| !intersects(&rectangle, &edges))
        .unwrap();

    largest.1.1
}

fn intersects(rectangle: &Rectangle, edges: &Vec<Edge>) -> bool {
    edges.iter().any(|edge| {
        if edge.a.y == edge.b.y {
            return rectangle.top_left.y < edge.a.y
                && rectangle.bottom_right.y > edge.a.y
                && edge.a.x.max(edge.b.x) > rectangle.top_left.x
                && edge.a.x.min(edge.b.x) < rectangle.bottom_right.x;
        }

        if edge.a.x == edge.b.x {
            return rectangle.top_left.x < edge.a.x
                && rectangle.bottom_right.x > edge.a.x
                && edge.a.y.max(edge.b.y) > rectangle.top_left.y
                && edge.a.y.min(edge.b.y) < rectangle.bottom_right.y;
        }

        panic!("Edge is neither horizontal nor vertical")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            24,
            run("7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3")
        );
    }
}
