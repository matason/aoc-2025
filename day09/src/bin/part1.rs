#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct Tile {
    x: usize,
    y: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct Rectangle {
    a: Tile,
    b: Tile,
    area: usize,
}

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    let tiles: Vec<Tile> = input
        .lines()
        .map(|line| {
            let coordinates: Vec<&str> = line.split(",").collect();
            Tile {
                x: coordinates[0].parse().unwrap(),
                y: coordinates[1].parse().unwrap(),
            }
        })
        .collect();

    let mut rectangles: Vec<Rectangle> = Vec::new();
    for p in tiles.iter() {
        for q in tiles.iter() {
            if p == q {
                continue;
            }

            let rectangle: Rectangle = Rectangle {
                a: *p,
                b: *q,
                area: (usize::abs_diff(p.x, q.x) + 1) * (usize::abs_diff(p.y, q.y) + 1),
            };

            if rectangles.contains(&rectangle) {
                continue;
            }

            rectangles.push(rectangle);
        }
    }

    rectangles.sort_by(|a, b| b.area.cmp(&a.area));
    rectangles[0].area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            50,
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
