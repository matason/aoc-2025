use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Tile {
    x: usize,
    y: usize,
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

    let mut areas: HashMap<(Tile, Tile), usize> = HashMap::new();
    for p in tiles.iter() {
        for q in tiles.iter() {
            if p == q {
                continue;
            }

            if areas.contains_key(&(*p, *q)) || areas.contains_key(&(*q, *p)) {
                continue;
            }
            let area = (usize::abs_diff(p.x, q.x) + 1) * (usize::abs_diff(p.y, q.y) + 1);

            areas.insert((*p, *q), area);
        }
    }

    let mut sorted_tiles: Vec<(&(Tile, Tile), &usize)> = areas.iter().collect();
    sorted_tiles.sort_by(|((_, _), a), ((_, _), b)| b.partial_cmp(a).unwrap());

    *sorted_tiles.first().unwrap().1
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
